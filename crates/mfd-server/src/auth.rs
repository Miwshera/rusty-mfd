//! Access control.
//!
//! A request from this computer needs no token. Every other request must send the token from the
//! config, as `Authorization: Bearer <token>` or `?token=<token>`.
//!
//! "From this computer" means a loopback peer address *and* a loopback `Host` (and `Origin`, if
//! the browser sends one). The extra checks stop a web page on another site from reading the
//! telemetry through the user's own browser (DNS rebinding, cross-site WebSocket).

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use axum::extract::{ConnectInfo, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::AppState;

pub(crate) fn is_loopback(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_loopback(),
        IpAddr::V6(v6) => {
            v6.is_loopback() || v6.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback())
        }
    }
}

/// The host part of `host[:port]`, `[v6]:port` or a URL's authority.
pub(crate) fn host_name(authority: &str) -> &str {
    if let Some(rest) = authority.strip_prefix('[') {
        return rest.split(']').next().unwrap_or("");
    }
    authority.rsplit_once(':').map_or(authority, |(h, port)| {
        if port.bytes().all(|b| b.is_ascii_digit()) {
            h
        } else {
            authority
        }
    })
}

pub(crate) fn is_local_name(host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    host == "localhost"
        || host.ends_with(".localhost")
        || host.parse::<IpAddr>().is_ok_and(is_loopback)
}

/// True for a request that this computer sent to a loopback address of this server.
#[must_use]
pub fn is_local_request(peer: SocketAddr, headers: &HeaderMap) -> bool {
    if !is_loopback(peer.ip()) {
        return false;
    }
    let host_ok = headers
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .is_none_or(|h| is_local_name(host_name(h)));
    let origin_ok = headers
        .get(header::ORIGIN)
        .and_then(|o| o.to_str().ok())
        .is_none_or(|o| {
            // `null` comes from file:// pages and sandboxed frames: not local.
            let authority = o.split_once("://").map_or("", |(_, rest)| rest);
            is_local_name(host_name(authority.split('/').next().unwrap_or("")))
        });
    host_ok && origin_ok
}

/// Compares in constant time, so the answer time does not leak how much of the token matched.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

/// The token sent with the request, from the header or the query.
fn sent_token<'a>(headers: &'a HeaderMap, query: Option<&'a str>) -> Option<&'a str> {
    let from_header = headers
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "));
    from_header.or_else(|| {
        query?
            .split('&')
            .find_map(|pair| pair.strip_prefix("token="))
    })
}

#[must_use]
pub fn token_ok(expected: &str, headers: &HeaderMap, query: Option<&str>) -> bool {
    !expected.is_empty() && sent_token(headers, query).is_some_and(|t| same(t, expected))
}

/// Middleware for `/api` and `/ws`.
pub async fn require_access(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Response {
    let headers = request.headers();
    let allowed =
        is_local_request(peer, headers) || token_ok(&state.token(), headers, request.uri().query());
    if allowed {
        next.run(request).await
    } else {
        tracing::debug!(%peer, uri = %request.uri().path(), "rejected request without a valid token");
        (
            StatusCode::UNAUTHORIZED,
            "a valid token is required for access from another device",
        )
            .into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    fn headers(pairs: &[(header::HeaderName, &str)]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for (k, v) in pairs {
            h.insert(k.clone(), HeaderValue::from_str(v).unwrap());
        }
        h
    }

    fn peer(ip: &str) -> SocketAddr {
        SocketAddr::new(ip.parse().unwrap(), 50000)
    }

    #[test]
    fn loopback_with_local_host_is_local() {
        let h = headers(&[(header::HOST, "127.0.0.1:2943")]);
        assert!(is_local_request(peer("127.0.0.1"), &h));
        let h = headers(&[
            (header::HOST, "localhost:2943"),
            (header::ORIGIN, "http://localhost:2943"),
        ]);
        assert!(is_local_request(peer("::1"), &h));
        let h = headers(&[(header::HOST, "[::1]:2943")]);
        assert!(is_local_request(peer("::ffff:127.0.0.1"), &h));
    }

    #[test]
    fn lan_peer_is_not_local() {
        let h = headers(&[(header::HOST, "localhost:2943")]);
        assert!(!is_local_request(peer("192.168.1.20"), &h));
    }

    #[test]
    fn rebinding_and_foreign_origin_are_not_local() {
        let h = headers(&[(header::HOST, "evil.example:2943")]);
        assert!(!is_local_request(peer("127.0.0.1"), &h));
        let h = headers(&[
            (header::HOST, "127.0.0.1:2943"),
            (header::ORIGIN, "https://evil.example"),
        ]);
        assert!(!is_local_request(peer("127.0.0.1"), &h));
        let h = headers(&[(header::HOST, "127.0.0.1:2943"), (header::ORIGIN, "null")]);
        assert!(!is_local_request(peer("127.0.0.1"), &h));
    }

    #[test]
    fn token_from_header_or_query() {
        let h = headers(&[(header::AUTHORIZATION, "Bearer abc123")]);
        assert!(token_ok("abc123", &h, None));
        assert!(!token_ok("abc124", &h, None));
        assert!(token_ok(
            "abc123",
            &HeaderMap::new(),
            Some("profile=x&token=abc123")
        ));
        assert!(!token_ok("abc123", &HeaderMap::new(), Some("token=abc")));
        assert!(!token_ok("", &HeaderMap::new(), Some("token=")));
    }
}
