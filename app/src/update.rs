//! Looks for new releases and installs them on request.
//!
//! The check reads `latest.json` from the newest GitHub release (see `mfd_core::update`).
//! Installing never starts on its own: only `/api/update/install`, i.e. the user's click.
//! - Windows installer and AppImage: tauri-plugin-updater downloads the installer or AppImage,
//!   verifies its signature against the public key in `tauri.conf.json`, installs, restarts.
//! - Portable copy: downloads the new program file, verifies it the same way, puts it in place
//!   of the running one (`self-replace`, which also handles Windows' lock on a running .exe)
//!   and starts it with the same arguments.

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::Duration;

use mfd_core::update::{
    InstallKind, LatestRelease, StatusCell, UpdateState, UpdateStatus, Updater, endpoint,
};
use tokio::sync::Notify;

/// The first check waits a little, so it does not compete with connecting to the game.
const FIRST_CHECK: Duration = Duration::from_secs(10);
const INTERVAL: Duration = Duration::from_secs(6 * 3600);
const TIMEOUT: Duration = Duration::from_secs(20);
/// A whole program file may take a while on a slow line.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(600);
/// Set for the process started after a portable update: it waits for the old one to free the
/// web server's port.
pub const RESTARTED_ENV: &str = "RUSTY_MFD_UPDATED";

/// The update key, the same one tauri-plugin-updater uses.
fn pubkey() -> String {
    serde_json::from_str::<serde_json::Value>(include_str!("../tauri.conf.json"))
        .ok()
        .and_then(|c| {
            c["plugins"]["updater"]["pubkey"]
                .as_str()
                .map(str::to_owned)
        })
        .unwrap_or_default()
}

pub struct AppUpdater {
    me: Weak<AppUpdater>,
    cell: StatusCell,
    enabled: AtomicBool,
    /// A check or installation is running.
    busy: AtomicBool,
    wake: Notify,
    client: reqwest::Client,
    runtime: tokio::runtime::Handle,
    install: InstallKind,
    /// The last `latest.json`.
    latest: Mutex<Option<LatestRelease>>,
    /// How this process was started, to start the new version the same way.
    exe: Option<PathBuf>,
    args: Vec<OsString>,
    #[cfg(feature = "gui")]
    app: std::sync::OnceLock<tauri::AppHandle>,
}

impl AppUpdater {
    /// Creates the updater and starts its periodic checks. Debug builds check only when asked to,
    /// or when `RUSTY_MFD_UPDATE_URL` points somewhere (for testing).
    pub fn start(
        runtime: &tokio::runtime::Handle,
        install: InstallKind,
        enabled: bool,
    ) -> Arc<Self> {
        // reqwest without a built-in TLS provider (see Cargo.toml); the first caller sets ring,
        // as tauri-plugin-updater does. rustls deprecates ring only for lacking post-quantum key
        // exchange, which a public release file does not need.
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let client = reqwest::Client::builder()
            .user_agent(concat!("rusty-mfd/", env!("CARGO_PKG_VERSION")))
            .timeout(TIMEOUT)
            .build()
            .unwrap_or_default();
        let updater = Arc::new_cyclic(|me| Self {
            me: me.clone(),
            cell: StatusCell::new(UpdateStatus::new(install, enabled)),
            enabled: AtomicBool::new(enabled),
            busy: AtomicBool::new(false),
            wake: Notify::new(),
            client,
            runtime: runtime.clone(),
            install,
            latest: Mutex::new(None),
            exe: std::env::current_exe().ok(),
            args: std::env::args_os().skip(1).collect(),
            #[cfg(feature = "gui")]
            app: std::sync::OnceLock::new(),
        });
        let periodic =
            !cfg!(debug_assertions) || std::env::var_os(mfd_core::update::URL_ENV).is_some();
        if periodic {
            let me = Arc::downgrade(&updater);
            runtime.spawn(async move {
                tokio::time::sleep(FIRST_CHECK).await;
                loop {
                    let Some(u) = me.upgrade() else { return };
                    if u.enabled.load(Ordering::Relaxed) {
                        u.clone().run_check().await;
                    }
                    let wake = async { u.wake.notified().await };
                    tokio::select! {
                        () = tokio::time::sleep(INTERVAL) => {}
                        () = wake => {}
                    }
                }
            });
        }
        updater
    }

    /// Gives the updater the window's app, which installs updates.
    #[cfg(feature = "gui")]
    pub fn attach(&self, app: tauri::AppHandle) {
        let _ = self.app.set(app);
    }

    fn me(&self) -> Option<Arc<Self>> {
        self.me.upgrade()
    }

    /// Runs `job` unless another check or installation is running.
    fn spawn_exclusive<F>(&self, job: impl FnOnce(Arc<Self>) -> F)
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let Some(me) = self.me() else { return };
        if self.busy.swap(true, Ordering::AcqRel) {
            return;
        }
        let fut = job(me.clone());
        self.runtime.spawn(async move {
            fut.await;
            me.busy.store(false, Ordering::Release);
        });
    }

    async fn run_check(self: Arc<Self>) {
        if self.busy.swap(true, Ordering::AcqRel) {
            return;
        }
        self.check_now().await;
        self.busy.store(false, Ordering::Release);
    }

    async fn check_now(&self) {
        let url = endpoint();
        self.cell.set_state(UpdateState::Checking);
        let result = async {
            let response = self
                .client
                .get(&url)
                .send()
                .await
                .map_err(|e| format!("cannot reach {url}: {e}"))?;
            // No release published yet.
            if response.status() == reqwest::StatusCode::NOT_FOUND {
                return Ok(None);
            }
            let response = response
                .error_for_status()
                .map_err(|e| format!("{url}: {e}"))?;
            let text = response.text().await.map_err(|e| e.to_string())?;
            LatestRelease::parse(&text).map(Some)
        }
        .await;
        match result {
            Ok(Some(latest)) => {
                tracing::info!(latest = %latest.version, "update check");
                self.cell.checked(&latest);
                *self.latest.lock().unwrap_or_else(PoisonError::into_inner) = Some(latest);
            }
            Ok(None) => self.cell.set_state(UpdateState::UpToDate),
            Err(e) => {
                tracing::warn!("update check failed: {e}");
                self.cell.failed(e);
            }
        }
    }

    async fn install_now(&self) {
        match self.install {
            InstallKind::Portable => self.install_portable().await,
            #[cfg(feature = "gui")]
            InstallKind::WindowsInstaller | InstallKind::AppImage => self.install_tauri().await,
            _ => self.cell.failed("this copy cannot update itself"),
        }
    }

    /// Replaces the program file of a portable copy and starts the new version.
    async fn install_portable(&self) {
        let latest = self
            .latest
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let Some(latest) = latest else {
            return self.cell.failed("check for updates first");
        };
        let asset = mfd_core::update::portable_platform().and_then(|p| latest.platforms.get(p));
        let Some(asset) = asset else {
            return self
                .cell
                .failed("this release has no portable program for this system");
        };
        let key = pubkey();
        if key.trim().is_empty() {
            return self
                .cell
                .failed("this build has no update key; download the new version instead");
        }
        let Some(exe) = self.exe.clone() else {
            return self.cell.failed("cannot find the running program file");
        };
        tracing::info!(version = %latest.version, url = %asset.url, "downloading portable update");
        let data = match self.download(&asset.url).await {
            Ok(d) => d,
            Err(e) => return self.cell.failed(e),
        };
        if let Err(e) = mfd_core::update::verify(&data, &asset.signature, &key, &latest.version) {
            tracing::error!("update rejected: {e}");
            return self.cell.failed(e);
        }
        self.cell.set_state(UpdateState::Installing);
        let replaced = tokio::task::spawn_blocking(move || replace_program(&exe, &data)).await;
        match replaced {
            Ok(Ok(())) => {
                tracing::info!(version = %latest.version, "update installed, restarting");
                self.restart();
            }
            Ok(Err(e)) => {
                tracing::error!("update failed: {e}");
                self.cell.failed(e);
            }
            Err(e) => self.cell.failed(e.to_string()),
        }
    }

    /// Downloads `url` into memory, reporting progress.
    async fn download(&self, url: &str) -> Result<Vec<u8>, String> {
        self.cell
            .set_state(UpdateState::Downloading { percent: Some(0) });
        let mut response = self
            .client
            .get(url)
            .timeout(DOWNLOAD_TIMEOUT)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|e| format!("download failed: {e}"))?;
        let total = response.content_length().filter(|t| *t > 0);
        let mut data = Vec::with_capacity(total.map_or(0, |t| usize::try_from(t).unwrap_or(0)));
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|e| format!("download failed: {e}"))?
        {
            data.extend_from_slice(&chunk);
            let percent =
                total.map(|t| u8::try_from((data.len() as u64 * 100 / t).min(100)).unwrap_or(100));
            self.cell.set_state(UpdateState::Downloading { percent });
        }
        Ok(data)
    }

    /// Starts the new program with this process's arguments, then ends this process. The new
    /// one waits for the web server's port (see `RESTARTED_ENV`).
    fn restart(&self) {
        let Some(exe) = &self.exe else { return };
        let child = std::process::Command::new(exe)
            .args(&self.args)
            .env(RESTARTED_ENV, "1")
            .spawn();
        if let Err(e) = child {
            self.cell
                .failed(format!("installed, but cannot start the new version: {e}"));
            return;
        }
        #[cfg(feature = "gui")]
        if let Some(app) = self.app.get() {
            app.exit(0);
            return;
        }
        std::process::exit(0);
    }

    #[cfg(feature = "gui")]
    async fn install_tauri(&self) {
        use tauri_plugin_updater::UpdaterExt;

        let Some(app) = self.app.get() else {
            self.cell.failed("updates install from the app window only");
            return;
        };
        if !has_pubkey(app) {
            self.cell
                .failed("this build has no update key; download the new version instead");
            return;
        }
        let url = match endpoint().parse() {
            Ok(u) => u,
            Err(e) => return self.cell.failed(format!("update URL: {e}")),
        };
        let update = async {
            app.updater_builder()
                .endpoints(vec![url])?
                .timeout(TIMEOUT)
                .build()?
                .check()
                .await
        }
        .await;
        let update = match update {
            Ok(Some(u)) => u,
            Ok(None) => return self.cell.set_state(UpdateState::UpToDate),
            Err(e) => return self.cell.failed(e.to_string()),
        };
        tracing::info!(version = %update.version, "installing update");
        let cell = self.cell.clone();
        let mut received: u64 = 0;
        self.cell
            .set_state(UpdateState::Downloading { percent: Some(0) });
        let result = update
            .download_and_install(
                |chunk, total| {
                    received += chunk as u64;
                    let percent = total
                        .filter(|t| *t > 0)
                        .map(|t| u8::try_from((received * 100 / t).min(100)).unwrap_or(100));
                    cell.set_state(UpdateState::Downloading { percent });
                },
                || cell.set_state(UpdateState::Installing),
            )
            .await;
        match result {
            // On Windows the installer has already ended this process; elsewhere restart.
            Ok(()) => app.restart(),
            Err(e) => {
                tracing::error!("update failed: {e}");
                self.cell.failed(e.to_string());
            }
        }
    }
}

/// Release builds carry the public key in `tauri.conf.json`; builds from source may not.
#[cfg(feature = "gui")]
fn has_pubkey(app: &tauri::AppHandle) -> bool {
    app.config()
        .plugins
        .0
        .get("updater")
        .and_then(|u| u.get("pubkey"))
        .and_then(|k| k.as_str())
        .is_some_and(|k| !k.trim().is_empty())
}

impl Updater for AppUpdater {
    fn status(&self) -> UpdateStatus {
        let mut s = self.cell.get();
        s.checks_enabled = self.enabled.load(Ordering::Relaxed);
        s
    }

    fn check(&self) {
        self.spawn_exclusive(|me| async move { me.check_now().await });
    }

    fn install(&self) {
        self.spawn_exclusive(|me| async move { me.install_now().await });
    }

    fn set_checks(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::Relaxed);
        self.cell.edit(|s| s.checks_enabled = enabled);
        if enabled {
            self.wake.notify_one();
        }
    }
}

/// Writes `data` next to `exe` and swaps it in. On Windows the running file cannot be
/// overwritten, only renamed; `self_replace` does that and removes the old file after exit.
fn replace_program(exe: &std::path::Path, data: &[u8]) -> Result<(), String> {
    let dir = exe.parent().ok_or("the program has no folder")?;
    let tmp = dir.join(format!(".rusty-mfd-update-{}", std::process::id()));
    let result = (|| {
        std::fs::write(&tmp, data).map_err(|e| {
            format!(
                "cannot write to {}: {e}. Download the new version instead.",
                dir.display()
            )
        })?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755))
                .map_err(|e| e.to_string())?;
        }
        self_replace::self_replace(&tmp).map_err(|e| format!("cannot replace the program: {e}"))
    })();
    let _ = std::fs::remove_file(&tmp);
    result
}
