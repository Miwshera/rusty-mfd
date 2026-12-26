//! Looks for new releases and installs them on request.
//!
//! The check reads `latest.json` from the newest GitHub release (see `mfd_core::update`).
//! Installing never starts on its own: only `/api/update/install`, i.e. the user's click.
//! - Windows installer and AppImage: tauri-plugin-updater downloads the installer or AppImage,
//!   verifies its signature against the public key in `tauri.conf.json`, installs, restarts.
//! - Portable copy: downloads the release's portable zip or tar.gz, verifies it the same way,
//!   unpacks it into its folder (the program through `self-replace`, which also handles
//!   Windows' lock on a running .exe) and starts the new program with the same arguments.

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
/// After a failed check, for example without Wi-Fi right after standby (see `next_check`).
const RETRY: Duration = Duration::from_secs(5 * 60);
const TIMEOUT: Duration = Duration::from_secs(20);
/// A whole package may take a while on a slow line.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(600);
/// Set for the process started after a portable update: it waits for the old one to free the
/// web server's port.
pub const RESTARTED_ENV: &str = "RUSTY_MFD_UPDATED";

/// How long to wait for the next check after `failures` failed ones in a row: 5, 10, 20 … minutes,
/// at most the usual interval.
fn next_check(failures: u32) -> Duration {
    match failures {
        0 => INTERVAL,
        n => RETRY.saturating_mul(1 << (n - 1).min(10)).min(INTERVAL),
    }
}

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

/// The HTTP client for the update check, the weather and RSI's status.
pub fn http_client(timeout: Duration) -> reqwest::Client {
    // reqwest without a built-in TLS provider (see Cargo.toml); the first caller sets ring,
    // as tauri-plugin-updater does. rustls deprecates ring only for lacking post-quantum key
    // exchange, which public files do not need.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    reqwest::Client::builder()
        .user_agent(concat!("rusty-mfd/", env!("CARGO_PKG_VERSION")))
        .timeout(timeout)
        .build()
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
        let client = http_client(TIMEOUT);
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
                let mut failures: u32 = 0;
                loop {
                    let Some(u) = me.upgrade() else { return };
                    if !u.enabled.load(Ordering::Relaxed) || u.clone().run_check().await {
                        failures = 0;
                    } else {
                        failures = failures.saturating_add(1);
                    }
                    let wake = async { u.wake.notified().await };
                    tokio::select! {
                        () = tokio::time::sleep(next_check(failures)) => {}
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

    /// Whether the check worked; not while another check or an installation is running.
    async fn run_check(self: Arc<Self>) -> bool {
        if self.busy.swap(true, Ordering::AcqRel) {
            return false;
        }
        let worked = self.check_now().await;
        self.busy.store(false, Ordering::Release);
        worked
    }

    /// Looks for a new version; whether that worked.
    async fn check_now(&self) -> bool {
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
        let worked = result.is_ok();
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
        worked
    }

    async fn install_now(&self) {
        match self.install {
            InstallKind::Portable => self.install_portable().await,
            #[cfg(feature = "gui")]
            InstallKind::WindowsInstaller | InstallKind::AppImage => self.install_tauri().await,
            _ => self.cell.failed("this copy cannot update itself"),
        }
    }

    /// Replaces the files of a portable copy with the new package and starts the new version.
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
                .failed("this release has no portable package for this system");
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
        let replaced = tokio::task::spawn_blocking(move || install_package(&exe, &data)).await;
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
        self.spawn_exclusive(|me| async move {
            me.check_now().await;
        });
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

/// The release name of the program inside a portable package.
const PROGRAM: &str = if cfg!(windows) {
    "rusty-mfd.exe"
} else {
    "rusty-mfd"
};
/// Upper limit for an unpacked package, against a hostile archive that unpacks to gigabytes.
const MAX_UNPACKED: u64 = 512 * 1024 * 1024;

/// One file of a portable package: its name (no folders) and content.
type PackageFile = (String, Vec<u8>);

/// Unpacks a portable package: the Windows zip (files at the top) or the Linux tar.gz (files
/// in a `rusty-mfd/` folder). Only plain files directly in the package are taken; anything with
/// another folder, `..` or a hidden name is refused, so a package cannot write outside the
/// program's folder.
fn unpack(data: &[u8]) -> Result<Vec<PackageFile>, String> {
    use std::io::Read as _;

    // Folder entries are skipped before this is asked.
    fn name_of(path: &std::path::Path) -> Result<String, String> {
        use std::path::Component;
        let parts: Vec<_> = path.components().collect();
        let name = match parts.as_slice() {
            [Component::Normal(n)] => n,
            [Component::Normal(dir), Component::Normal(n)] if *dir == "rusty-mfd" => n,
            _ => {
                return Err(format!(
                    "unexpected path in the package: {}",
                    path.display()
                ));
            }
        };
        let name = name
            .to_str()
            .ok_or("a file name in the package is not UTF-8")?;
        if name.starts_with('.') {
            return Err(format!("unexpected file in the package: {name}"));
        }
        Ok(name.to_owned())
    }
    let mut files = Vec::new();
    let mut total: u64 = 0;
    let mut add = |name: String, content: Vec<u8>| -> Result<(), String> {
        total += content.len() as u64;
        if total > MAX_UNPACKED {
            return Err("the package is too large".into());
        }
        files.push((name, content));
        Ok(())
    };
    if data.starts_with(b"PK") {
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(data))
            .map_err(|e| format!("cannot read the zip: {e}"))?;
        for i in 0..zip.len() {
            let mut entry = zip
                .by_index(i)
                .map_err(|e| format!("cannot read the zip: {e}"))?;
            if entry.is_dir() {
                continue;
            }
            let path = entry
                .enclosed_name()
                .ok_or_else(|| format!("unsafe path in the package: {}", entry.name()))?;
            let name = name_of(&path)?;
            let mut content = Vec::new();
            (&mut entry)
                .take(MAX_UNPACKED + 1)
                .read_to_end(&mut content)
                .map_err(|e| format!("cannot unpack {name}: {e}"))?;
            add(name, content)?;
        }
    } else if data.starts_with(&[0x1f, 0x8b]) {
        let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(data));
        for entry in tar
            .entries()
            .map_err(|e| format!("cannot read the tar.gz: {e}"))?
        {
            let mut entry = entry.map_err(|e| format!("cannot read the tar.gz: {e}"))?;
            match entry.header().entry_type() {
                tar::EntryType::Directory => continue,
                tar::EntryType::Regular => {}
                other => return Err(format!("unexpected entry in the package: {other:?}")),
            }
            let path = entry
                .path()
                .map_err(|e| format!("cannot read the tar.gz: {e}"))?
                .into_owned();
            let name = name_of(&path)?;
            let mut content = Vec::new();
            (&mut entry)
                .take(MAX_UNPACKED + 1)
                .read_to_end(&mut content)
                .map_err(|e| format!("cannot unpack {name}: {e}"))?;
            add(name, content)?;
        }
    } else {
        return Err("the download is neither a zip nor a tar.gz".into());
    }
    if !files.iter().any(|(n, _)| n == PROGRAM) {
        return Err(format!("the package contains no {PROGRAM}"));
    }
    Ok(files)
}

/// Unpacks the package into the folder of `exe`: first the other files (licences, README),
/// each written beside and then renamed over the old one, then the program. On Windows the
/// running program cannot be overwritten, only renamed; `self_replace` does that and removes
/// the old file after exit.
fn install_package(exe: &std::path::Path, data: &[u8]) -> Result<(), String> {
    let files = unpack(data)?;
    let dir = exe.parent().ok_or("the program has no folder")?;
    let cannot_write = |e: std::io::Error| {
        format!(
            "cannot write to {}: {e}. Download the new version instead.",
            dir.display()
        )
    };
    let mut program = None;
    for (name, content) in files {
        if name == PROGRAM {
            program = Some(content);
            continue;
        }
        let tmp = dir.join(format!(".rusty-mfd-update-{name}"));
        std::fs::write(&tmp, &content).map_err(cannot_write)?;
        if let Err(e) = std::fs::rename(&tmp, dir.join(&name)) {
            let _ = std::fs::remove_file(&tmp);
            return Err(cannot_write(e));
        }
    }
    let program = program.ok_or("the package contains no program")?;
    let tmp = dir.join(format!(".rusty-mfd-update-{}", std::process::id()));
    let result = (|| {
        std::fs::write(&tmp, &program).map_err(cannot_write)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_checks_are_repeated_sooner() {
        let minutes = |failures| next_check(failures).as_secs() / 60;
        assert_eq!(minutes(0), 6 * 60);
        assert_eq!([1, 2, 3, 4].map(minutes), [5, 10, 20, 40]);
        assert_eq!(minutes(7), 320);
        assert_eq!(minutes(8), 6 * 60);
        assert_eq!(minutes(u32::MAX), 6 * 60);
    }

    fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        let mut zip = zip::ZipWriter::new(&mut out);
        for (name, content) in files {
            zip.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            std::io::Write::write_all(&mut zip, content).unwrap();
        }
        zip.finish().unwrap();
        out.into_inner()
    }

    fn tar_gz_of(files: &[(&str, &[u8])]) -> Vec<u8> {
        let gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        let mut tar = tar::Builder::new(gz);
        for (name, content) in files {
            let mut header = tar::Header::new_gnu();
            header.set_size(content.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            tar.append_data(&mut header, name, *content).unwrap();
        }
        tar.into_inner().unwrap().finish().unwrap()
    }

    fn names(files: &[PackageFile]) -> Vec<&str> {
        let mut n: Vec<_> = files.iter().map(|(n, _)| n.as_str()).collect();
        n.sort_unstable();
        n
    }

    #[test]
    fn unpacks_the_windows_zip() {
        let data = zip_of(&[(PROGRAM, b"new program"), ("LICENSE.txt", b"licence")]);
        let files = unpack(&data).unwrap();
        assert_eq!(names(&files), {
            let mut n = vec![PROGRAM, "LICENSE.txt"];
            n.sort_unstable();
            n
        });
    }

    #[test]
    fn unpacks_the_linux_tar_gz_with_its_folder() {
        let program = format!("rusty-mfd/{PROGRAM}");
        let data = tar_gz_of(&[(&program, b"new program"), ("rusty-mfd/NOTICE.txt", b"n")]);
        let files = unpack(&data).unwrap();
        assert!(
            files
                .iter()
                .any(|(n, c)| n == PROGRAM && c == b"new program")
        );
        assert!(files.iter().any(|(n, _)| n == "NOTICE.txt"));
    }

    #[test]
    fn refuses_packages_that_write_elsewhere() {
        let bad = zip_of(&[(PROGRAM, b"x"), ("other/evil.dll", b"x")]);
        assert!(unpack(&bad).unwrap_err().contains("unexpected path"));
        let hidden = zip_of(&[(PROGRAM, b"x"), (".profile", b"x")]);
        assert!(unpack(&hidden).is_err());
        let no_program = zip_of(&[("LICENSE.txt", b"x")]);
        assert!(unpack(&no_program).unwrap_err().contains("no "));
        assert!(unpack(b"not an archive").is_err());
    }
}
