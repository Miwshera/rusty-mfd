//! `/ws`: the snapshot stream.
//!
//! Query parameters:
//! - `profile=<id>`: the display profile the client renders; the `hello` message carries it.
//! - `fit=true`: without `profile`, fill the client's window instead of using the default profile.
//! - `rate=<hz>`: snapshots per second, 1 to the configured maximum (default: the maximum).
//! - `fields=a,b,c`: only these catalog fields, for small devices.
//! - `speed=kmh|mph|ms`, `temperature=celsius|fahrenheit`: display units for this client;
//!   default: the units in the config (Setup in the UI).
//!
//! Messages from the server, as JSON text:
//! - `{"type":"hello", "version", "mode", "profile", "catalog": [...]}` once.
//! - `{"type":"snapshot", ...}`: see `mfd_core::snapshot::Snapshot`.
//! - `{"type":"moved", "from", "port"}`: the server changed its port; connect to the new one.
//!   The server then closes the connection.
//!
//! When nothing changes, the last snapshot is sent again every few seconds: a client that hears
//! nothing for longer has lost the server.
//!
//! Messages from the client are ignored.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message, Utf8Bytes, WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, Query, State};
use axum::http::HeaderMap;
use axum::response::Response;
use mfd_core::profiles::DisplayProfile;
use mfd_core::snapshot::{FieldDefDto, Snapshot};
use mfd_core::units::{SpeedUnit, TemperatureUnit, Units};
use serde::{Deserialize, Serialize};
use tokio::sync::watch;

use crate::{AppState, Mode};

/// The longest silence. The UI connects again after three times as long (telemetry.svelte.ts).
const HEARTBEAT: Duration = Duration::from_secs(5);

#[derive(Debug, Default, Deserialize)]
pub struct WsQuery {
    profile: Option<String>,
    /// A phone or tablet that fits the screens to itself, unless `profile` names one.
    #[serde(default)]
    fit: bool,
    rate: Option<u32>,
    fields: Option<String>,
    speed: Option<SpeedUnit>,
    temperature: Option<TemperatureUnit>,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Outgoing<'a> {
    Hello {
        version: &'static str,
        mode: &'a Mode,
        profile: &'a DisplayProfile,
        catalog: &'a [FieldDefDto],
    },
    Snapshot(&'a Snapshot),
    Moved {
        from: u16,
        port: u16,
    },
}

fn to_text(msg: &Outgoing<'_>) -> Message {
    Message::Text(Utf8Bytes::from(
        serde_json::to_string(msg).expect("snapshots serialise"),
    ))
}

pub async fn upgrade(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(query): Query<WsQuery>,
    ws: WebSocketUpgrade,
) -> Response {
    let address = state.listening.watch();
    // This computer needs no token, so a new one does not concern it.
    let token =
        (!crate::auth::is_local_request(peer, &headers)).then(|| state.token_replaced.subscribe());
    ws.on_upgrade(move |socket| run(socket, state, query, peer, address, token))
}

/// Waits until the token this client came with is replaced.
async fn token_replaced(token: Option<watch::Receiver<()>>) {
    if let Some(mut token) = token
        && token.changed().await.is_ok()
    {
        return;
    }
    std::future::pending().await
}

/// Streams until the client leaves, the server moves away from it or its token is replaced.
async fn run(
    mut socket: WebSocket,
    state: Arc<AppState>,
    query: WsQuery,
    peer: SocketAddr,
    address: watch::Receiver<Option<SocketAddr>>,
    token: Option<watch::Receiver<()>>,
) {
    let moved = tokio::select! {
        () = stream(&mut socket, state, query) => None,
        moved = server_left(peer, address) => moved,
        () = token_replaced(token) => None,
    };
    // The client may be gone without a goodbye: do not wait for it forever.
    let _ = tokio::time::timeout(Duration::from_secs(2), async {
        if let Some(message) = moved {
            socket.send(to_text(&message)).await?;
        }
        socket.send(Message::Close(None)).await
    })
    .await;
}

/// Waits until this client's connection no longer fits the server's address. Another device is
/// dropped when the server serves this computer only (`None`); after a change of the port the
/// client gets the new one.
async fn server_left(
    peer: SocketAddr,
    mut address: watch::Receiver<Option<SocketAddr>>,
) -> Option<Outgoing<'static>> {
    let from = address.borrow().map(|a| a.port());
    loop {
        let now = *address.borrow_and_update();
        if let (Some(now), Some(from)) = (now, from) {
            if now.ip().is_loopback() && !crate::auth::is_loopback(peer.ip()) {
                return None;
            }
            if now.port() != from {
                return Some(Outgoing::Moved {
                    from,
                    port: now.port(),
                });
            }
        }
        if address.changed().await.is_err() {
            // The server is shutting down; the stream ends by itself.
            std::future::pending::<()>().await;
        }
    }
}

async fn stream(socket: &mut WebSocket, state: Arc<AppState>, query: WsQuery) {
    let profile = state.profile_for(query.profile.as_deref(), query.fit);
    let max_rate = state.config().server.max_rate_hz.max(1);
    let rate = query.rate.unwrap_or(max_rate).clamp(1, max_rate);
    let min_gap = Duration::from_secs_f64(1.0 / f64::from(rate));
    let fields: Option<Vec<String>> = query.fields.map(|f| {
        f.split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect()
    });

    let hello = Outgoing::Hello {
        version: env!("CARGO_PKG_VERSION"),
        mode: &state.mode,
        profile: &profile,
        catalog: &state.catalog,
    };
    if socket.send(to_text(&hello)).await.is_err() {
        return;
    }

    let mut rx = state.hub.subscribe();
    rx.mark_changed();
    loop {
        tokio::select! {
            changed = rx.changed() => if changed.is_err() { break },
            () = tokio::time::sleep(HEARTBEAT) => {}
            incoming = socket.recv() => match incoming {
                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                Some(Ok(_)) => continue,
            },
        }
        let snap = rx.borrow_and_update().clone();
        // The config can change while the client is connected (Setup), so read it each time.
        let configured = state.config().units;
        let units = Units {
            speed: query.speed.unwrap_or(configured.speed),
            temperature: query.temperature.unwrap_or(configured.temperature),
        };
        let snap = if units == Units::default() {
            snap
        } else {
            Arc::new(snap.with_units(units))
        };
        let snap = match &fields {
            Some(ids) => Arc::new(snap.filtered(ids)),
            None => snap,
        };
        if socket
            .send(to_text(&Outgoing::Snapshot(&snap)))
            .await
            .is_err()
        {
            break;
        }
        // Throttle: later snapshots wait in the watch channel; only the newest is sent.
        tokio::time::sleep(min_gap).await;
    }
}
