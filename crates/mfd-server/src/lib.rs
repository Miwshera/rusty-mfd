//! The integrated web server of rusty-mfd.
//!
//! - `/` serves the embedded UI.
//! - `/ws` streams snapshots as JSON (see [`ws`]).
//! - `/api/...` reads and changes the settings.
//!
//! The GUI window loads the same pages from this server, so the GUI and every browser, tablet or
//! other device share one code path.

pub mod api;
pub mod assets;
pub mod auth;
pub mod listener;
pub mod ws;

use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

pub use listener::{Server, start};

use axum::Router;
use axum::routing::{get, post, put};
use mfd_core::config::Config;
use mfd_core::hub::Hub;
use mfd_core::profiles::{DisplayProfile, ProfileStore};
use mfd_core::snapshot::{FieldDefDto, field_defs};
use serde::Serialize;

/// Where the telemetry comes from.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", content = "name", rename_all = "snake_case")]
pub enum Mode {
    /// The game.
    Live,
    /// A generated scenario.
    Mock(String),
    /// A capture file.
    Replay(String),
}

pub struct AppState {
    pub hub: Hub,
    pub mode: Mode,
    config: RwLock<Config>,
    config_path: Option<PathBuf>,
    profiles: RwLock<ProfileStore>,
    /// The default profile for browsers for this run only (`--profile` without a window); never
    /// saved. Choosing a default in the settings ends it.
    profile_override: RwLock<Option<String>>,
    pub catalog: Vec<FieldDefDto>,
    /// Where the server listens; the settings can move it.
    pub listening: listener::Listening,
    /// Fires when the token is replaced. WebSockets opened with the old one watch it.
    pub(crate) token_replaced: tokio::sync::watch::Sender<()>,
    /// Looks for and installs new versions; set by the app. Without it, `/api/update` reports
    /// that checks are off.
    pub updater: std::sync::OnceLock<Arc<dyn mfd_core::update::Updater>>,
    /// Gives the app window a profile's size and place; set by the app's window. Without it
    /// (headless), `/api/window/profile` answers 404.
    pub window: std::sync::OnceLock<WindowHook>,
    /// Whether the app window is borderless fullscreen now.
    pub window_fullscreen: std::sync::atomic::AtomicBool,
    /// Whether the app window can hide in a system tray.
    pub window_tray: std::sync::atomic::AtomicBool,
    /// Asks RSI's status page; set by the app.
    pub rsi_status: std::sync::OnceLock<Arc<dyn mfd_core::rsi_status::RsiStatusSource>>,
    /// Fetches the weather; set by the app.
    pub weather: std::sync::OnceLock<Arc<dyn mfd_core::weather::WeatherSource>>,
    /// Starts the RSI Launcher; set by the app.
    pub launcher: std::sync::OnceLock<LauncherHook>,
    /// Starts the app window at login; set by the app when it has a window.
    pub autostart: std::sync::OnceLock<Arc<dyn Autostart>>,
    /// When the launcher was last started, so that a double tap starts it once.
    pub(crate) launcher_started: std::sync::Mutex<Option<std::time::Instant>>,
}

/// Starting RustyMFD when the user logs in.
pub trait Autostart: Send + Sync {
    fn enabled(&self) -> bool;
    /// # Errors
    /// A message for the user when the system refuses.
    fn set(&self, on: bool) -> Result<(), String>;
}

/// Starts the program at this path.
pub type LauncherHook = Arc<dyn Fn(&std::path::Path) -> Result<(), String> + Send + Sync>;

/// What the settings ask of the app window.
#[derive(Debug, PartialEq)]
pub enum WindowCommand {
    /// Take this profile's size and monitor.
    Profile(mfd_core::profiles::DisplayProfile),
    /// Borderless fullscreen on the window's monitor, or back to a framed window.
    Fullscreen(bool),
    /// In front of all other windows, or not.
    OnTop(bool),
    /// Whether taps take the focus changed in the config.
    TapFocus,
    /// The page needs the keyboard, or no longer. `on_tap`: it has a text field that asks for the
    /// keyboard when it is tapped.
    Keyboard { wanted: bool, on_tap: bool },
    /// Keep the display on while the window is visible, or no longer.
    Awake(bool),
    /// Out of the tray, to the front.
    Show,
    /// Into the tray.
    Hide,
    /// End the program.
    Quit,
    /// The page shows the question what closing should do.
    Asked,
    /// The texts of the tray menu, in the language of the window.
    TrayLabels { show: String, quit: String },
    /// The tray settings in the config changed.
    TraySettings,
}

/// Applies a command to the app window.
pub type WindowHook = Arc<dyn Fn(WindowCommand) + Send + Sync>;

impl AppState {
    #[must_use]
    pub fn new(hub: Hub, mode: Mode, config: Config, config_path: Option<PathBuf>) -> Self {
        let profiles = ProfileStore::load(
            mfd_core::config::user_profiles_dir().as_deref(),
            config.custom_profile.clone(),
        );
        Self {
            hub,
            mode,
            config: RwLock::new(config),
            config_path,
            profiles: RwLock::new(profiles),
            profile_override: RwLock::new(None),
            catalog: field_defs(),
            listening: listener::Listening::default(),
            token_replaced: tokio::sync::watch::Sender::new(()),
            updater: std::sync::OnceLock::new(),
            window: std::sync::OnceLock::new(),
            window_fullscreen: std::sync::atomic::AtomicBool::new(false),
            window_tray: std::sync::atomic::AtomicBool::new(false),
            rsi_status: std::sync::OnceLock::new(),
            weather: std::sync::OnceLock::new(),
            launcher: std::sync::OnceLock::new(),
            autostart: std::sync::OnceLock::new(),
            launcher_started: std::sync::Mutex::new(None),
        }
    }

    pub fn config(&self) -> RwLockReadGuard<'_, Config> {
        self.config.read().unwrap_or_else(PoisonError::into_inner)
    }

    /// Changes the config and saves it.
    pub fn update_config<R>(&self, edit: impl FnOnce(&mut Config) -> R) -> R {
        let mut guard: RwLockWriteGuard<'_, Config> =
            self.config.write().unwrap_or_else(PoisonError::into_inner);
        let result = edit(&mut guard);
        if let Some(path) = &self.config_path
            && let Err(e) = guard.save(path)
        {
            tracing::error!("cannot save the config: {e}");
        }
        result
    }

    pub fn profiles(&self) -> RwLockReadGuard<'_, ProfileStore> {
        self.profiles.read().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn set_custom_profile(&self, profile: DisplayProfile) {
        self.profiles
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .set_custom(profile.clone());
        self.update_config(|c| c.custom_profile = profile);
    }

    #[must_use]
    pub fn token(&self) -> String {
        self.config().server.token.clone()
    }

    /// Makes a new token and disconnects every device that uses the old one.
    pub fn replace_token(&self) {
        self.update_config(|c| c.server.token = mfd_core::config::new_token());
        self.token_replaced.send_replace(());
    }

    /// Makes `id` the default profile for browsers for this run, without saving it (`None`
    /// goes back to the configured one).
    pub fn set_profile_override(&self, id: Option<String>) {
        *self
            .profile_override
            .write()
            .unwrap_or_else(PoisonError::into_inner) = id;
    }

    /// The id of the default profile for browsers: this run's override, else the configured one.
    #[must_use]
    pub fn default_profile_id(&self) -> String {
        self.profile_override
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
            .unwrap_or_else(|| self.config().profile.clone())
    }

    /// The profile for a page: the one it names, else the default. A page that asks to `fit`
    /// (phones, tablets) fills its own window instead: the default is made for the display of this
    /// computer. A profile given for this run (`--profile`) is meant for the browsers and stays.
    #[must_use]
    pub fn profile_for(&self, id: Option<&str>, fit: bool) -> DisplayProfile {
        let named = id.is_some_and(|id| self.profiles().get(id).is_some());
        let overridden = self
            .profile_override
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some();
        if fit && !named && !overridden {
            return self.profile_or_default(Some(mfd_core::profiles::FIT_WINDOW_ID));
        }
        self.profile_or_default(id)
    }

    /// The profile by id, or the default.
    #[must_use]
    pub fn profile_or_default(&self, id: Option<&str>) -> DisplayProfile {
        let profiles = self.profiles();
        id.and_then(|id| profiles.get(id))
            .or_else(|| profiles.get(&self.default_profile_id()))
            .or_else(|| profiles.get(mfd_core::profiles::CUSTOM_ID))
            .cloned()
            .unwrap_or_else(DisplayProfile::default_custom)
    }
}

pub fn router(state: Arc<AppState>) -> Router {
    let protected = Router::new()
        .route("/ws", get(ws::upgrade))
        .route("/api/info", get(api::info))
        .route("/api/catalog", get(api::catalog))
        .route("/api/snapshot", get(api::snapshot))
        .route("/api/profiles", get(api::profiles))
        .route("/api/profiles/custom", put(api::put_custom_profile))
        .route("/api/config", put(api::put_config))
        .route("/api/server", put(api::put_server))
        .route("/api/token", post(api::replace_token))
        .route(
            "/api/passphrase",
            post(api::post_passphrase).delete(api::delete_passphrase),
        )
        .route("/api/reconnect", post(api::reconnect))
        .route("/api/update", get(api::update_status))
        .route("/api/update/check", post(api::update_check))
        .route("/api/update/install", post(api::update_install))
        .route("/api/window/profile", post(api::window_profile))
        .route("/api/window/fullscreen", put(api::window_fullscreen))
        .route("/api/window/tray", put(api::window_tray))
        .route("/api/window/on-top", put(api::window_on_top))
        .route("/api/window/tap-focus", put(api::window_tap_focus))
        .route("/api/window/autostart", put(api::window_autostart))
        .route("/api/window/action", post(api::window_action))
        .route("/api/rsi-status", get(api::get_rsi_status))
        .route("/api/weather", get(api::get_weather))
        .route("/api/launcher", put(api::put_launcher))
        .route("/api/launcher/start", post(api::start_launcher))
        .route("/api/actions", get(api::get_actions).put(api::put_actions))
        .route("/api/actions/{name}", post(api::trigger_action))
        .route("/api/layouts/{profile}", get(api::get_layouts))
        .route(
            "/api/layouts/{profile}/{screen}",
            put(api::put_layout).delete(api::delete_layout),
        )
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth::require_access,
        ));

    Router::new()
        .route("/api/health", get(api::health))
        .merge(protected)
        .fallback(assets::serve)
        .with_state(state)
}

/// The URLs under which other devices reach a server bound to `addr`, the likeliest first.
#[must_use]
pub fn lan_urls(addr: SocketAddr) -> Vec<String> {
    if !addr.ip().is_unspecified() {
        return if addr.ip().is_loopback() {
            Vec::new()
        } else {
            vec![format!("http://{addr}/")]
        };
    }
    let mut ips: Vec<IpAddr> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter(|i| !i.is_loopback())
        .map(|i| i.ip())
        .filter(|ip| addr.is_ipv6() || ip.is_ipv4())
        .filter(|ip| match ip {
            // Link-local IPv6 needs a zone id that browsers do not accept.
            IpAddr::V6(v6) => !v6.is_unicast_link_local(),
            IpAddr::V4(_) => true,
        })
        .collect();
    ips.sort_by_key(|ip| (home_rank(*ip), *ip));
    ips.dedup();
    ips.into_iter()
        .map(|ip| format!("http://{}/", SocketAddr::new(ip, addr.port())))
        .collect()
}

/// Sorts the addresses by how likely a phone at home reaches them: home networks, then other
/// private ones, then the rest (a VPN, for example). The first one is offered first.
fn home_rank(ip: IpAddr) -> u8 {
    match ip {
        IpAddr::V4(v4) => match v4.octets() {
            [192, 168, ..] => 0,
            [10, ..] => 1,
            _ if v4.is_private() => 2,
            // Given to itself: this network has no router that hands out addresses.
            _ if v4.is_link_local() => 5,
            _ => 3,
        },
        IpAddr::V6(_) => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_networks_come_first() {
        let sorted = [
            "192.168.2.10",
            "192.168.178.76",
            "10.0.0.5",
            "172.20.0.1",
            "100.86.236.144",
            "fd00::1",
            "169.254.7.7",
        ];
        let mut ips: Vec<IpAddr> = sorted.iter().rev().map(|s| s.parse().unwrap()).collect();
        ips.sort_by_key(|ip| (home_rank(*ip), *ip));
        assert_eq!(
            ips.iter().map(ToString::to_string).collect::<Vec<_>>(),
            sorted
        );
    }
}
