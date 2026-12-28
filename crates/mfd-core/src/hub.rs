//! The telemetry hub: one connection to the game, fanned out as snapshots to any number of
//! clients.
//!
//! The hub runs the SDK's game task (connect, stream, reconnect) and a pump task that turns each
//! new frame into a [`Snapshot`] on a `watch` channel. Clients read the newest snapshot at their
//! own pace, so a slow client never holds up the game connection.

use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use sc_telemetry_client::{ConnectionStatus, GameTask, Link, Passphrase, stream};
use sc_telemetry_proto::v1::TriggerableAction;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::snapshot::{Snapshot, Snapshotter};

/// How often the pump re-evaluates without a new frame, so that a debounce can finish and a
/// stalled stream shows up.
const TICK: Duration = Duration::from_millis(100);

/// How long retries stay fast (at most `LAUNCH_RETRY_CAP` apart) after a connect. Ten years, so in
/// practice always: the game can start at any time, long after RustyMFD.
const FAST_RETRY: Duration = Duration::from_secs(10 * 365 * 24 * 60 * 60);

struct Session {
    task: GameTask,
    pump: JoinHandle<()>,
    receivers: stream::Receivers,
}

impl Session {
    fn stop(self) {
        self.task.abort();
        self.pump.abort();
    }
}

struct Inner {
    session: Option<Session>,
    addr: String,
    record: Option<PathBuf>,
}

/// A cheap handle; clone it freely.
#[derive(Clone)]
pub struct Hub {
    inner: Arc<Mutex<Inner>>,
    out: watch::Sender<Arc<Snapshot>>,
}

impl Hub {
    /// A hub with no connection. `record` writes every received frame to a capture file.
    #[must_use]
    pub fn new(record: Option<PathBuf>) -> Self {
        let (out, _) = watch::channel(Arc::new(Snapshot::empty(&ConnectionStatus::disconnected())));
        Self {
            inner: Arc::new(Mutex::new(Inner {
                session: None,
                addr: String::new(),
                record,
            })),
            out,
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The newest snapshot, and every later one.
    #[must_use]
    pub fn subscribe(&self) -> watch::Receiver<Arc<Snapshot>> {
        self.out.subscribe()
    }

    #[must_use]
    pub fn latest(&self) -> Arc<Snapshot> {
        self.out.borrow().clone()
    }

    /// The address of the current or last connection.
    #[must_use]
    pub fn addr(&self) -> String {
        self.lock().addr.clone()
    }

    /// (Re)connects to `addr`. Stops the previous connection first. Must run inside a tokio
    /// runtime.
    pub fn connect(&self, addr: String, passphrase: Option<Passphrase>) {
        let mut inner = self.lock();
        let after_rejection = inner
            .session
            .as_ref()
            .is_some_and(|s| *s.receivers.status.borrow() == ConnectionStatus::Unauthenticated);
        if let Some(old) = inner.session.take() {
            old.stop();
        }
        tracing::info!(%addr, passphrase = passphrase.is_some(), "connecting to the game");
        let (senders, receivers) = stream::channels();
        let task = stream::spawn(
            stream::Dial {
                addr: addr.clone(),
                passphrase,
                after_rejection,
                fast_until: Some(tokio::time::Instant::now() + FAST_RETRY),
            },
            senders,
        );
        let pump = tokio::spawn(pump(
            receivers.clone(),
            self.out.clone(),
            inner.record.clone(),
        ));
        inner.addr = addr;
        inner.session = Some(Session {
            task,
            pump,
            receivers,
        });
    }

    /// Stops the connection. Clients see `offline`.
    pub fn disconnect(&self) {
        if let Some(old) = self.lock().session.take() {
            old.stop();
        }
        self.out
            .send_replace(Arc::new(Snapshot::empty(&ConnectionStatus::disconnected())));
    }

    /// Skips the retry delay of the current connection.
    pub fn reconnect_now(&self) {
        if let Some(s) = &self.lock().session {
            s.task.reconnect_now();
        }
    }

    /// The live gRPC link, for game actions. `None` while not connected.
    #[must_use]
    pub fn link(&self) -> Option<Link> {
        self.lock()
            .session
            .as_ref()
            .and_then(|s| s.receivers.channel.borrow().clone())
    }

    /// The actions that the game lets clients trigger, once the game has sent the list.
    #[must_use]
    pub fn actions(&self) -> Option<Arc<[TriggerableAction]>> {
        self.lock()
            .session
            .as_ref()
            .and_then(|s| s.receivers.actions.borrow().clone())
    }
}

/// Writes frames to a capture file, each sequence once.
struct Recorder {
    out: BufWriter<std::fs::File>,
    path: PathBuf,
    last_seq: Option<u64>,
    frames: u64,
    last_flush: Instant,
}

impl Recorder {
    fn open(path: PathBuf) -> Option<Self> {
        // A new connection (another address or passphrase) continues the recording.
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path);
        match file {
            Ok(file) => {
                tracing::info!(path = %path.display(), "recording telemetry");
                Some(Self {
                    out: BufWriter::new(file),
                    path,
                    last_seq: None,
                    frames: 0,
                    last_flush: Instant::now(),
                })
            }
            Err(e) => {
                tracing::error!(path = %path.display(), "cannot record: {e}");
                None
            }
        }
    }

    fn write(&mut self, frame: &sc_telemetry_proto::v1::TelemetryStreamResponse) {
        let seq = frame.header.map(|h| h.sequence);
        if seq.is_some() && seq == self.last_seq {
            return;
        }
        self.last_seq = seq;
        if let Err(e) = sc_telemetry_mock::capture::write_frame(&mut self.out, frame) {
            tracing::error!(path = %self.path.display(), "recording failed: {e}");
            return;
        }
        self.frames += 1;
        if self.last_flush.elapsed() > Duration::from_secs(2) {
            let _ = self.out.flush();
            self.last_flush = Instant::now();
        }
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        let _ = self.out.flush();
        tracing::info!(path = %self.path.display(), frames = self.frames, "recording closed");
    }
}

async fn pump(
    mut rx: stream::Receivers,
    out: watch::Sender<Arc<Snapshot>>,
    record: Option<PathBuf>,
) {
    let mut snapshotter = Snapshotter::new();
    let mut recorder = record.and_then(Recorder::open);
    let mut tick = tokio::time::interval(TICK);
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut last_status = rx.status.borrow().clone();

    loop {
        tokio::select! {
            changed = rx.frames.changed() => if changed.is_err() { break },
            changed = rx.status.changed() => if changed.is_err() { break },
            _ = tick.tick() => {}
        }
        let status = rx.status.borrow_and_update().clone();
        if status != last_status {
            match &status {
                ConnectionStatus::Disconnected {
                    last_error: Some(e),
                } => {
                    tracing::warn!("game connection lost: {e}");
                }
                ConnectionStatus::Unauthenticated => {
                    tracing::warn!("the game rejected the passphrase");
                }
                s => tracing::info!("game connection: {s:?}"),
            }
            last_status = status.clone();
        }
        let frame = rx.frames.borrow_and_update().clone();
        if let (Some(rec), Some(f)) = (recorder.as_mut(), frame.as_ref()) {
            rec.write(f);
        }
        let contract = rx.contract.borrow().current().cloned();
        let snap = snapshotter.build(&status, frame.as_ref(), contract.as_ref(), Instant::now());

        // Wake clients only when something they can see changed.
        out.send_if_modified(|cur| {
            let changed = cur.seq != snap.seq
                || cur.context != snap.context
                || cur.status.state != snap.status.state
                || cur.status.error != snap.status.error;
            if changed {
                *cur = Arc::new(snap);
            }
            changed
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::Context;
    use crate::mock_scenarios::scenario;

    #[tokio::test]
    async fn streams_snapshots_from_the_mock() {
        let mock = sc_telemetry_mock::MockServer::builder()
            .frames(scenario("on-foot").unwrap())
            .interval(Duration::from_millis(5))
            .start()
            .await;
        let hub = Hub::new(None);
        let mut rx = hub.subscribe();
        hub.connect(mock.addr().to_string(), None);
        let snap = tokio::time::timeout(Duration::from_secs(10), async {
            loop {
                rx.changed().await.unwrap();
                let s = rx.borrow_and_update().clone();
                if s.context == Context::OnFoot {
                    return s;
                }
            }
        })
        .await
        .expect("an on-foot snapshot");
        assert!(snap.fields.contains_key("heart_rate"));
        hub.disconnect();
        assert_eq!(hub.latest().context, Context::Offline);
    }

    #[tokio::test]
    async fn wrong_passphrase_is_reported() {
        let mock = sc_telemetry_mock::MockServer::builder()
            .frames(scenario("on-foot").unwrap())
            .passphrase("right")
            .start()
            .await;
        let hub = Hub::new(None);
        let mut rx = hub.subscribe();
        hub.connect(mock.addr().to_string(), Passphrase::parse("wrong").unwrap());
        tokio::time::timeout(Duration::from_secs(10), async {
            loop {
                rx.changed().await.unwrap();
                if rx.borrow_and_update().context == Context::AuthFailed {
                    break;
                }
            }
        })
        .await
        .expect("auth failure");
        assert_eq!(hub.latest().status.state, "auth_failed");
    }

    #[test]
    fn a_new_connection_continues_the_recording() {
        let path = std::env::temp_dir().join(format!("mfd-rec-{}.sccap", std::process::id()));
        for frame in &scenario("on-foot").unwrap()[..2] {
            Recorder::open(path.clone()).unwrap().write(frame);
        }
        let frames = sc_telemetry_mock::capture::read_file(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(frames.len(), 2);
    }
}
