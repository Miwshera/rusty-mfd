//! Where the web server listens, and moving it while it runs.
//!
//! The settings switch between "this computer only" and "other devices too" and choose the port.
//! Both take effect at once: the server binds the new address and stops listening on the old one.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, PoisonError};
use std::time::Duration;

use anyhow::Context as _;
use tokio::net::TcpListener;
use tokio::sync::{oneshot, watch};

use crate::{AppState, router};

/// How often a port that is still held is tried again, 25 ms apart.
const RETRIES: u32 = 40;

/// The state of the listener, part of [`AppState`].
pub struct Listening {
    /// The address in use. Open WebSockets watch it.
    addr: watch::Sender<Option<SocketAddr>>,
    /// Stops the running server. The lock also keeps two moves from overlapping.
    stop: tokio::sync::Mutex<Option<oneshot::Sender<()>>>,
    /// The configured address, when it was taken at the start and another one is in use.
    unavailable: std::sync::Mutex<Option<SocketAddr>>,
}

impl Default for Listening {
    fn default() -> Self {
        Self {
            addr: watch::Sender::new(None),
            stop: tokio::sync::Mutex::new(None),
            unavailable: std::sync::Mutex::new(None),
        }
    }
}

impl Listening {
    /// The address the server listens on, once it runs.
    #[must_use]
    pub fn addr(&self) -> Option<SocketAddr> {
        *self.addr.borrow()
    }

    #[must_use]
    pub fn watch(&self) -> watch::Receiver<Option<SocketAddr>> {
        self.addr.subscribe()
    }

    /// The configured address, if it was taken at the start and a substitute is in use.
    #[must_use]
    pub fn unavailable(&self) -> Option<SocketAddr> {
        *self
            .unavailable
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub fn set_unavailable(&self, addr: Option<SocketAddr>) {
        *self
            .unavailable
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = addr;
    }
}

/// A running server.
pub struct Server {
    pub addr: SocketAddr,
    pub task: tokio::task::JoinHandle<()>,
}

async fn bind(addr: SocketAddr) -> std::io::Result<TcpListener> {
    if addr.ip().is_unspecified() && addr.port() != 0 {
        // Windows lets a wildcard address share its port with a program on 127.0.0.1, which would
        // then get this computer's requests. Make sure that nobody is there.
        drop(TcpListener::bind((Ipv4Addr::LOCALHOST, addr.port())).await?);
    }
    TcpListener::bind(addr).await
}

/// Binds a port that this server is just giving up: waits until it is free.
async fn bind_patiently(addr: SocketAddr) -> std::io::Result<TcpListener> {
    let mut tries = 0;
    loop {
        match bind(addr).await {
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse && tries < RETRIES => {
                tries += 1;
                tokio::time::sleep(Duration::from_millis(25)).await;
            }
            result => return result,
        }
    }
}

/// Serves on `listener` until the returned sender fires (or is dropped). Then the listener
/// closes at once; requests in progress are still answered.
fn serve(
    state: Arc<AppState>,
    listener: TcpListener,
) -> (oneshot::Sender<()>, tokio::task::JoinHandle<()>) {
    let (stop, stopped) = oneshot::channel::<()>();
    let app = router(state).into_make_service_with_connect_info::<SocketAddr>();
    let task = tokio::spawn(async move {
        let server = axum::serve(listener, app).with_graceful_shutdown(async move {
            stopped.await.ok();
        });
        if let Err(e) = server.await {
            tracing::error!("web server stopped: {e}");
        }
    });
    (stop, task)
}

/// Binds `addr` and serves in a background task. Port 0 picks a free port.
///
/// # Errors
/// The [`std::io::Error`] of the failed bind, with the address as context.
pub async fn start(state: Arc<AppState>, addr: SocketAddr) -> anyhow::Result<Server> {
    let mut running = state.listening.stop.lock().await;
    let listener = bind(addr)
        .await
        .with_context(|| format!("cannot listen on {addr}"))?;
    let addr = listener.local_addr()?;
    let (stop, task) = serve(state.clone(), listener);
    *running = Some(stop);
    state.listening.addr.send_replace(Some(addr));
    Ok(Server { addr, task })
}

/// Moves the running server to `addr`. If that fails, it stays where it was.
async fn rebind(state: &Arc<AppState>, addr: SocketAddr) -> anyhow::Result<()> {
    let mut running = state.listening.stop.lock().await;
    let old = state.listening.addr();
    if old == Some(addr) {
        state.listening.set_unavailable(None);
        return Ok(());
    }
    let listener = match old {
        // 127.0.0.1 and 0.0.0.0 cannot hold the same port together: give it up first. Do not wait
        // for the old server's task: it still answers the request that asked for this move.
        Some(old) if old.port() == addr.port() => {
            running.take();
            match bind_patiently(addr).await {
                Ok(l) => l,
                Err(e) => {
                    match bind_patiently(old).await {
                        Ok(l) => *running = Some(serve(state.clone(), l).0),
                        Err(e) => tracing::error!("cannot listen on {old} again: {e}"),
                    }
                    return Err(e).with_context(|| format!("cannot listen on {addr}"));
                }
            }
        }
        _ => bind(addr)
            .await
            .with_context(|| format!("cannot listen on {addr}"))?,
    };
    // Replacing the sender drops the old one, which stops the old server.
    *running = Some(serve(state.clone(), listener).0);
    state.listening.set_unavailable(None);
    state.listening.addr.send_replace(Some(addr));
    Ok(())
}

/// Opens the server to other devices or closes it to them, and sets its port: now and, when that
/// worked, for the next start.
///
/// # Errors
/// When the address cannot be bound. The server then stays where it was and nothing is saved.
pub async fn set_network(
    state: Arc<AppState>,
    remote: bool,
    port: u16,
) -> anyhow::Result<SocketAddr> {
    // A task of its own: a browser that hangs up must not stop the move halfway.
    tokio::spawn(async move {
        let ip = match wanted(&state) {
            // An address from the config file or --bind stays while the switch does.
            Some(a) if a.ip().is_loopback() != remote => a.ip(),
            _ if remote => IpAddr::from(Ipv4Addr::UNSPECIFIED),
            _ => IpAddr::from(Ipv4Addr::LOCALHOST),
        };
        let addr = SocketAddr::new(ip, port);
        rebind(&state, addr).await?;
        state.update_config(|c| {
            c.server.bind = ip;
            c.server.port = port;
        });
        log_addresses(&state, addr);
        Ok(addr)
    })
    .await?
}

/// The address the user asked for: the one in use, unless it only stands in for a taken one.
#[must_use]
pub fn wanted(state: &AppState) -> Option<SocketAddr> {
    state
        .listening
        .unavailable()
        .or_else(|| state.listening.addr())
}

/// Logs where the UI is found, on this computer and from other devices.
pub fn log_addresses(state: &AppState, addr: SocketAddr) {
    let local = if addr.ip().is_unspecified() {
        SocketAddr::new(Ipv4Addr::LOCALHOST.into(), addr.port())
    } else {
        addr
    };
    tracing::info!("UI: http://{local}/");
    for url in crate::lan_urls(addr) {
        tracing::info!("from other devices: {url}?token={}", state.token());
    }
}
