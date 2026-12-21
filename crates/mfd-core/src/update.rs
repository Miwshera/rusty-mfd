//! Update checks against the GitHub releases of rusty-mfd.
//!
//! The release pipeline publishes a `latest.json` (Tauri's updater format) with every release.
//! The app reads it at start and every few hours, and the UI shows a banner when a newer
//! version exists. Installing happens only when the user presses the button:
//! - the Windows installer and the Linux AppImage update through tauri-plugin-updater;
//! - a portable copy (unpacked zip or tar.gz) unpacks the new package over its own files;
//! - anything else (a build from source, a distribution package) only links to the download.
//!
//! Every download must carry a minisign signature by this project's update key, bound to the
//! announced version (see `verify`).
//!
//! The check fetches one file from GitHub; GitHub sees the IP address, nothing else is sent. It
//! can be turned off with `[updates] check = false`.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use base64::Engine as _;

use serde::{Deserialize, Serialize};

/// Where the newest release describes itself.
pub const LATEST_JSON_URL: &str =
    "https://github.com/Miwshera/rusty-mfd/releases/latest/download/latest.json";
/// The page people download from.
pub const RELEASES_URL: &str = "https://github.com/Miwshera/rusty-mfd/releases/latest";
/// The page of one release: append `v<version>`.
pub const RELEASES_TAG_URL: &str = "https://github.com/Miwshera/rusty-mfd/releases/tag/";
/// Overrides `LATEST_JSON_URL`, for testing against a local file server.
pub const URL_ENV: &str = "RUSTY_MFD_UPDATE_URL";

/// The endpoint to ask, honouring `RUSTY_MFD_UPDATE_URL`.
#[must_use]
pub fn endpoint() -> String {
    std::env::var(URL_ENV)
        .ok()
        .filter(|u| !u.is_empty())
        .unwrap_or_else(|| LATEST_JSON_URL.to_owned())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdateConfig {
    /// Look for a new version at start and every few hours.
    pub check: bool,
}

impl Default for UpdateConfig {
    fn default() -> Self {
        Self { check: true }
    }
}

/// The file every release package puts next to the program. A program without it was not
/// unpacked from a release package (a build from source, or a distribution package).
pub const PACKAGE_MARKER: &str = "LICENSE-StarCitizen-SDK.txt";

/// How this copy was installed, which decides whether and how it can update itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InstallKind {
    /// The Windows installer: the next installer runs over it.
    WindowsInstaller,
    /// A Linux AppImage: the file is replaced.
    AppImage,
    /// Unpacked from the zip or tar.gz into a folder it may write to: the new package is
    /// unpacked over it.
    Portable,
    /// A build from source, a distribution package, or a portable copy in a read-only folder:
    /// only a hint.
    Unmanaged,
}

impl InstallKind {
    /// Looks at the running program: the Windows installer puts `uninstall.exe` next to it, an
    /// AppImage runs with `$APPIMAGE` set, a release package has `PACKAGE_MARKER` next to it.
    #[must_use]
    pub fn detect() -> Self {
        let exe = std::env::current_exe().ok();
        Self::from_parts(
            exe.as_deref().and_then(Path::parent),
            std::env::var_os("APPIMAGE").is_some(),
        )
    }

    fn from_parts(exe_dir: Option<&Path>, appimage: bool) -> Self {
        if appimage {
            return Self::AppImage;
        }
        let Some(dir) = exe_dir else {
            return Self::Unmanaged;
        };
        if cfg!(windows) && dir.join("uninstall.exe").is_file() {
            Self::WindowsInstaller
        } else if dir.join(PACKAGE_MARKER).is_file() && writable(dir) {
            Self::Portable
        } else {
            Self::Unmanaged
        }
    }

    #[must_use]
    pub fn can_self_update(self) -> bool {
        !matches!(self, Self::Unmanaged)
    }
}

/// Whether a file can be created in `dir` (a read-only folder or USB stick cannot take the update).
fn writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".rusty-mfd-write-test-{}", std::process::id()));
    let ok = std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

/// The `latest.json` platform entry for the portable package (zip or tar.gz) of this system.
#[must_use]
pub fn portable_platform() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => Some("windows-x86_64-portable"),
        ("linux", "x86_64") => Some("linux-x86_64-portable"),
        _ => None,
    }
}

/// What the updater is doing.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UpdateState {
    /// Not checked yet, or checks are off.
    Idle,
    Checking,
    /// Checked: nothing newer.
    UpToDate,
    Available,
    /// `percent` is `None` while the size is unknown.
    Downloading {
        percent: Option<u8>,
    },
    /// Download done; the installer runs and the app restarts.
    Installing,
    Error {
        message: String,
    },
}

#[derive(Clone, Debug, Serialize)]
pub struct UpdateStatus {
    pub current: String,
    /// The newest published version, once known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest: Option<String>,
    /// Release notes from `latest.json`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// The release page, for "What's new" and for portable copies.
    pub release_url: String,
    pub install: InstallKind,
    /// Whether this request may start the installation: an installed copy, asked from this
    /// computer. The server fills it in per request.
    pub can_install: bool,
    pub checks_enabled: bool,
    pub state: UpdateState,
}

impl UpdateStatus {
    #[must_use]
    pub fn new(install: InstallKind, checks_enabled: bool) -> Self {
        Self {
            current: env!("CARGO_PKG_VERSION").to_owned(),
            latest: None,
            notes: None,
            release_url: RELEASES_URL.to_owned(),
            install,
            can_install: false,
            checks_enabled,
            state: UpdateState::Idle,
        }
    }
}

/// The status, shared between the updater's tasks and the web server.
#[derive(Clone, Debug)]
pub struct StatusCell(Arc<Mutex<UpdateStatus>>);

impl StatusCell {
    #[must_use]
    pub fn new(status: UpdateStatus) -> Self {
        Self(Arc::new(Mutex::new(status)))
    }

    #[must_use]
    pub fn get(&self) -> UpdateStatus {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn edit(&self, f: impl FnOnce(&mut UpdateStatus)) {
        f(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner));
    }

    pub fn set_state(&self, state: UpdateState) {
        self.edit(|s| s.state = state);
    }

    /// Records the result of a check.
    pub fn checked(&self, latest: &LatestRelease) {
        self.edit(|s| {
            let newer = is_newer(&s.current, &latest.version);
            s.latest = Some(latest.version.clone());
            s.release_url = format!("{RELEASES_TAG_URL}v{}", latest.version);
            s.notes = latest.notes.clone().filter(|n| !n.trim().is_empty());
            s.state = if newer {
                UpdateState::Available
            } else {
                UpdateState::UpToDate
            };
        });
    }

    /// Records a failed check or installation.
    pub fn failed(&self, message: impl Into<String>) {
        self.set_state(UpdateState::Error {
            message: message.into(),
        });
    }
}

/// The parts of `latest.json` the updater needs.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct LatestRelease {
    pub version: String,
    #[serde(default)]
    pub notes: Option<String>,
    /// Download and signature per platform, e.g. `windows-x86_64-nsis`, `linux-x86_64-portable`.
    #[serde(default)]
    pub platforms: BTreeMap<String, PlatformAsset>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PlatformAsset {
    pub url: String,
    /// The `.sig` file of the download: base64 of a minisign signature.
    pub signature: String,
}

/// Checks that `data` was signed with the key `pubkey` (both in the base64 form of Tauri's
/// updater: `tauri.conf.json` and `latest.json`) for exactly `version`. The version sits in the
/// signed trusted comment, so a tampered `latest.json` cannot pass off an older release as new.
///
/// # Errors
/// With a short reason if anything does not match.
pub fn verify(data: &[u8], signature: &str, pubkey: &str, version: &str) -> Result<(), String> {
    let text = |b64: &str, what: &str| -> Result<String, String> {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(b64.trim())
            .map_err(|e| format!("{what}: {e}"))?;
        String::from_utf8(bytes).map_err(|_| format!("{what}: not text"))
    };
    let key = minisign_verify::PublicKey::decode(&text(pubkey, "update key")?)
        .map_err(|e| format!("update key: {e}"))?;
    let sig = minisign_verify::Signature::decode(&text(signature, "signature")?)
        .map_err(|e| format!("signature: {e}"))?;
    key.verify(data, &sig, false).map_err(|_| {
        "the signature does not match: the download was not made by RustyMFD's release build"
            .to_owned()
    })?;
    let signed = sig
        .trusted_comment()
        .split('\t')
        .find_map(|f| f.strip_prefix("version:"))
        .ok_or("the signature names no version")?;
    let same = match (
        semver::Version::parse(signed.trim_start_matches('v')),
        semver::Version::parse(version.trim_start_matches('v')),
    ) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    };
    if same {
        Ok(())
    } else {
        Err(format!(
            "the download was signed for version {signed}, not {version}"
        ))
    }
}

impl LatestRelease {
    /// Parses `latest.json`. Versions may carry a leading `v`.
    ///
    /// # Errors
    /// If the text is not such a JSON document or the version is no semantic version.
    pub fn parse(json: &str) -> Result<Self, String> {
        let mut latest: Self =
            serde_json::from_str(json).map_err(|e| format!("latest.json: {e}"))?;
        latest.version = latest.version.trim_start_matches('v').to_owned();
        semver::Version::parse(&latest.version)
            .map_err(|e| format!("latest.json: version {}: {e}", latest.version))?;
        Ok(latest)
    }
}

/// Whether `latest` is newer than `current` (semantic versions; pre-releases count as older than
/// their release). Anything unparsable is never newer.
#[must_use]
pub fn is_newer(current: &str, latest: &str) -> bool {
    let parse = |v: &str| semver::Version::parse(v.trim_start_matches('v')).ok();
    match (parse(current), parse(latest)) {
        (Some(c), Some(l)) => l > c,
        _ => false,
    }
}

/// What the web server asks of the app's updater. Each call returns at once; the work runs in
/// the background and shows in `status()`.
pub trait Updater: Send + Sync {
    fn status(&self) -> UpdateStatus;
    /// Looks for a new version now.
    fn check(&self);
    /// Downloads and installs the available version, then restarts. Only for installed copies.
    fn install(&self);
    /// Turns the periodic checks on or off.
    fn set_checks(&self, enabled: bool);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_semantically() {
        assert!(is_newer("0.1.0", "0.1.1"));
        assert!(is_newer("0.1.9", "0.1.10"));
        assert!(is_newer("0.2.0-rc.1", "0.2.0"));
        assert!(is_newer("0.1.0", "v0.2.0"));
        assert!(!is_newer("0.2.0", "0.2.0"));
        assert!(!is_newer("0.2.0", "0.1.9"));
        assert!(!is_newer("0.2.0", "0.2.0-rc.1"));
        assert!(!is_newer("0.1.0", "banana"));
    }

    #[test]
    fn parses_tauri_latest_json() {
        let json = r#"{
            "version": "v0.3.0",
            "notes": "Weapons grouped.",
            "pub_date": "2026-12-22T10:00:00Z",
            "platforms": {"windows-x86_64": {"signature": "x", "url": "https://example.invalid/a.exe"}}
        }"#;
        let latest = LatestRelease::parse(json).unwrap();
        assert_eq!(latest.version, "0.3.0");
        assert_eq!(latest.notes.as_deref(), Some("Weapons grouped."));
        assert!(LatestRelease::parse(r#"{"version":"soon"}"#).is_err());
        assert!(LatestRelease::parse("<html>").is_err());
    }

    #[test]
    fn a_check_sets_the_state() {
        let cell = StatusCell::new(UpdateStatus::new(InstallKind::Portable, true));
        cell.checked(&LatestRelease {
            version: "99.0.0".into(),
            notes: Some("  ".into()),
            ..LatestRelease::default()
        });
        let s = cell.get();
        assert_eq!(s.state, UpdateState::Available);
        assert_eq!(s.latest.as_deref(), Some("99.0.0"));
        assert_eq!(s.notes, None);
        assert!(s.release_url.ends_with("/releases/tag/v99.0.0"));
        cell.checked(&LatestRelease {
            version: "0.0.1".into(),
            ..LatestRelease::default()
        });
        assert_eq!(cell.get().state, UpdateState::UpToDate);
    }

    #[test]
    fn install_kind() {
        let tmp = std::env::temp_dir().join(format!("rusty-mfd-kind-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        assert_eq!(InstallKind::from_parts(None, true), InstallKind::AppImage);
        assert_eq!(InstallKind::from_parts(None, false), InstallKind::Unmanaged);
        // A build from source: no marker.
        assert_eq!(
            InstallKind::from_parts(Some(&tmp), false),
            InstallKind::Unmanaged
        );
        // Unpacked from a release package.
        std::fs::write(tmp.join(PACKAGE_MARKER), "licence").unwrap();
        assert_eq!(
            InstallKind::from_parts(Some(&tmp), false),
            InstallKind::Portable
        );
        std::fs::remove_dir_all(&tmp).unwrap();
        assert!(!InstallKind::Unmanaged.can_self_update());
        assert!(InstallKind::Portable.can_self_update());
        assert!(InstallKind::AppImage.can_self_update());
    }

    // Signed with a throwaway key (`tauri signer sign --app-version 0.2.0`); only the public
    // half is here.
    const TEST_PUBKEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEJEMEM3NTE5RkVFN0YzMTEKUldRUjgrZitHWFVNdlZjTWVYQi83Wm5EN3c3NVJEUlZ5Wk9SMVcvUEdCR0s0c1A4WUtIL2ZoTUUK";
    const TEST_SIG: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVRUjgrZitHWFVNdlZ1SHFuL3oxMkRXaDVDVGI4dk5QdTB5Y0xJNk9zckQ5V2ZNaXREb0JBdWF6aEFqODJtcXQwZlpYSjZhV1JYMW5rMnJTZlc1NWJhOHp0WTJFMUFjWGdzPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk3ODY4MDc1CWZpbGU6cGF5bG9hZC5iaW4JdmVyc2lvbjowLjIuMApHcnErTWRTRkwzbVZTYWxlVEw3MjZrK0lBbHNLc1Z5d2xnZkpXbU05emRUcjN0T1dVSXUxOHRESFhtZkxNQVN5RzRMRGh4dmtObERhUk9EaU4wQ1NBUT09Cg==";
    const TEST_DATA: &[u8] = b"rusty-mfd test payload\n";

    #[test]
    fn signatures_are_checked_with_their_version() {
        assert_eq!(verify(TEST_DATA, TEST_SIG, TEST_PUBKEY, "0.2.0"), Ok(()));
        assert_eq!(verify(TEST_DATA, TEST_SIG, TEST_PUBKEY, "v0.2.0"), Ok(()));
        // An old release announced as a newer one.
        assert!(
            verify(TEST_DATA, TEST_SIG, TEST_PUBKEY, "0.3.0")
                .unwrap_err()
                .contains("0.2.0")
        );
        // Changed data.
        assert!(verify(b"something else", TEST_SIG, TEST_PUBKEY, "0.2.0").is_err());
        // No or a wrong key.
        assert!(verify(TEST_DATA, TEST_SIG, "", "0.2.0").is_err());
        assert!(verify(TEST_DATA, TEST_SIG, "bm9wZQ==", "0.2.0").is_err());
    }

    #[test]
    fn latest_json_platforms() {
        let latest = LatestRelease::parse(
            r#"{"version":"0.2.0","platforms":{"linux-x86_64-portable":{"url":"https://example.invalid/x","signature":"c2ln"}}}"#,
        )
        .unwrap();
        assert_eq!(latest.platforms["linux-x86_64-portable"].signature, "c2ln");
    }
}
