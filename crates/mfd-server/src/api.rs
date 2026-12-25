//! The JSON endpoints under `/api`.

use std::net::SocketAddr;
use std::ops::Not;
use std::sync::Arc;

use axum::Json;
use axum::extract::{ConnectInfo, Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use mfd_core::Passphrase;
use mfd_core::config::OnClose;
use mfd_core::profiles::{DisplayProfile, ProfileEntry};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{AppState, Mode, lan_urls};

fn error(status: StatusCode, message: impl Into<String>) -> Response {
    (status, Json(json!({ "error": message.into() }))).into_response()
}

pub async fn health(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let snap = state.hub.latest();
    Json(json!({
        "ok": true,
        "version": env!("CARGO_PKG_VERSION"),
        "game": snap.status.state,
        "context": snap.context,
    }))
}

#[derive(Serialize)]
pub struct Info {
    version: &'static str,
    mode: Mode,
    game_addr: String,
    /// The address in use, which the command line can set for one run.
    active_addr: String,
    has_passphrase: bool,
    profile: String,
    units: mfd_core::units::Units,
    server: ServerInfo,
    /// The app window, when RustyMFD runs with one.
    #[serde(skip_serializing_if = "Option::is_none")]
    window: Option<WindowInfo>,
    launcher: LauncherInfo,
}

#[derive(Serialize)]
struct LauncherInfo {
    /// The button can start it.
    found: bool,
    /// This request may set the path (it comes from the computer that runs RustyMFD).
    can_change: bool,
    /// The program, only for this computer: other devices need no paths from it.
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<String>,
    /// The path is the usual one, not one from the settings.
    default: bool,
}

/// Where the launcher is, and whether it is there.
async fn launcher_info(
    config: mfd_core::launcher::LauncherConfig,
    startable: bool,
    local: bool,
) -> LauncherInfo {
    let default = config.path.is_empty();
    // A path on a sleeping network drive can block.
    let (found, target) =
        tokio::task::spawn_blocking(move || (config.locate().is_ok(), config.target()))
            .await
            .unwrap_or((false, None));
    LauncherInfo {
        found: found && startable,
        can_change: local,
        path: target.filter(|_| local).map(|p| p.display().to_string()),
        default,
    }
}

#[derive(Serialize)]
struct WindowInfo {
    fullscreen: bool,
    /// The system has a tray the window can hide in.
    tray: bool,
    on_close: OnClose,
    start_minimized: bool,
    always_on_top: bool,
    tap_takes_focus: bool,
    /// Starts when the user logs in; missing if the system has no way to do that.
    #[serde(skip_serializing_if = "Option::is_none")]
    autostart: Option<bool>,
}

#[derive(Serialize)]
struct ServerInfo {
    bind: String,
    port: u16,
    token: String,
    /// URLs for other devices, with the token. Empty while the server listens on loopback only.
    lan_urls: Vec<String>,
    /// Other devices may connect (as chosen, even while `port_in_use` keeps them out).
    remote: bool,
    /// This request may change the address (it comes from the computer that runs RustyMFD).
    can_change: bool,
    /// The chosen port, if it was taken at the start: the server then uses another one, for this
    /// computer only.
    #[serde(skip_serializing_if = "Option::is_none")]
    port_in_use: Option<u16>,
}

pub async fn info(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Json<Info> {
    let config = state.config().clone();
    let listen = state.listening.addr();
    let addr = state.hub.addr();
    let has_passphrase = match state.mode {
        Mode::Live => {
            let addr = addr.clone();
            tokio::task::spawn_blocking(move || mfd_core::secret::load(&addr).is_some())
                .await
                .unwrap_or(false)
        }
        _ => false,
    };
    let local = crate::auth::is_local_request(peer, &headers);
    let launcher = launcher_info(
        config.launcher.clone(),
        state.launcher.get().is_some(),
        local,
    )
    .await;
    Json(Info {
        version: env!("CARGO_PKG_VERSION"),
        mode: state.mode.clone(),
        game_addr: config.game_addr.clone(),
        active_addr: addr,
        has_passphrase,
        profile: state.default_profile_id(),
        units: config.units,
        server: ServerInfo {
            bind: listen.map_or_else(|| config.server.bind.to_string(), |a| a.ip().to_string()),
            port: listen.map_or(config.server.port, |a| a.port()),
            lan_urls: listen
                .map(lan_urls)
                .unwrap_or_default()
                .into_iter()
                .map(|u| format!("{u}?token={}", config.server.token))
                .collect(),
            token: config.server.token,
            remote: crate::listener::wanted(&state)
                .map_or(config.server.bind, |a| a.ip())
                .is_loopback()
                .not(),
            can_change: local,
            port_in_use: state.listening.unavailable().map(|a| a.port()),
        },
        window: state.window.get().map(|_| WindowInfo {
            fullscreen: state
                .window_fullscreen
                .load(std::sync::atomic::Ordering::Relaxed),
            tray: state.window_tray.load(std::sync::atomic::Ordering::Relaxed),
            on_close: config.window.on_close,
            start_minimized: config.window.start_minimized,
            always_on_top: config.window.always_on_top,
            tap_takes_focus: config.window.tap_takes_focus,
            autostart: state.autostart.get().map(|a| a.enabled()),
        }),
        launcher,
    })
}

pub async fn catalog(State(state): State<Arc<AppState>>) -> Response {
    Json(&state.catalog).into_response()
}

pub async fn snapshot(State(state): State<Arc<AppState>>) -> Response {
    let units = state.config().units;
    Json(state.hub.latest().with_units(units)).into_response()
}

pub async fn profiles(State(state): State<Arc<AppState>>) -> Json<Vec<ProfileEntry>> {
    Json(state.profiles().entries().cloned().collect())
}

pub async fn put_custom_profile(
    State(state): State<Arc<AppState>>,
    Json(mut profile): Json<DisplayProfile>,
) -> Response {
    profile.id = mfd_core::profiles::CUSTOM_ID.to_owned();
    if let Err(e) = profile.validate() {
        return error(StatusCode::BAD_REQUEST, e.to_string());
    }
    state.set_custom_profile(profile.clone());
    Json(profile).into_response()
}

#[derive(Deserialize)]
pub struct ConfigPatch {
    game_addr: Option<String>,
    profile: Option<String>,
    units: Option<mfd_core::units::Units>,
    updates: Option<mfd_core::update::UpdateConfig>,
    weather: Option<mfd_core::weather::WeatherConfig>,
    rsi_status: Option<mfd_core::rsi_status::RsiStatusConfig>,
    emotes: Option<mfd_core::config::EmotesConfig>,
}

fn valid_addr(addr: &str) -> bool {
    !addr.is_empty() && addr.len() <= 255 && !addr.contains(char::is_whitespace)
}

pub async fn put_config(
    State(state): State<Arc<AppState>>,
    Json(mut patch): Json<ConfigPatch>,
) -> Response {
    if let Some(weather) = &mut patch.weather {
        match mfd_core::weather::clean_location(&weather.location) {
            Ok(location) => weather.location = location,
            Err(e) => return error(StatusCode::BAD_REQUEST, e),
        }
    }
    if let Some(favourites) = patch.emotes.as_ref().and_then(|e| e.favourites.as_ref())
        && let Err(e) = mfd_core::actions::validate_favourites(favourites)
    {
        return error(StatusCode::BAD_REQUEST, e);
    }
    if let Some(profile) = &patch.profile
        && state.profiles().get(profile).is_none()
    {
        return error(
            StatusCode::BAD_REQUEST,
            format!("unknown profile `{profile}`"),
        );
    }
    if let Some(addr) = &patch.game_addr {
        if !valid_addr(addr) {
            return error(
                StatusCode::BAD_REQUEST,
                "the game address must look like host:port",
            );
        }
        if !matches!(state.mode, Mode::Live) {
            return error(
                StatusCode::CONFLICT,
                "the game address cannot change during mock or replay",
            );
        }
    }
    if let (Some(u), Some(updater)) = (&patch.updates, state.updater.get()) {
        updater.set_checks(u.check);
    }
    if patch.profile.is_some() {
        // A default chosen in the settings replaces the one from the command line.
        state.set_profile_override(None);
    }
    let new_addr = state.update_config(|c| {
        if let Some(p) = patch.profile {
            c.profile = p;
        }
        if let Some(u) = patch.units {
            c.units = u;
        }
        if let Some(u) = &patch.updates {
            c.updates = u.clone();
        }
        if let Some(w) = patch.weather {
            c.weather = w;
        }
        if let Some(r) = patch.rsi_status {
            c.rsi_status = r;
        }
        if let Some(e) = patch.emotes {
            c.emotes = e;
        }
        match patch.game_addr {
            Some(addr) if addr != c.game_addr => {
                c.game_addr = addr.clone();
                Some(addr)
            }
            _ => None,
        }
    });
    if let Some(addr) = new_addr {
        let stored = {
            let addr = addr.clone();
            tokio::task::spawn_blocking(move || mfd_core::secret::load(&addr))
                .await
                .ok()
                .flatten()
        };
        let passphrase = stored.and_then(|p| Passphrase::parse(&p).ok().flatten());
        state.hub.connect(addr, passphrase);
    }
    StatusCode::NO_CONTENT.into_response()
}

#[derive(Deserialize)]
pub struct ServerPatch {
    /// Let other devices connect (with the token), or only this computer.
    remote: bool,
    port: u16,
}

/// True if `addr` (`host:port`) is this port on this computer.
fn is_local_port(addr: &str, port: u16) -> bool {
    addr.rsplit_once(':')
        .is_some_and(|(_, p)| p.parse() == Ok(port))
        && crate::auth::is_local_name(crate::auth::host_name(addr))
}

/// Moves the web server: open to other devices or not, and its port. Takes effect at once and
/// stays for the next start. Only from this computer: another device must not be able to open
/// the server, nor to lock everyone else out.
pub async fn put_server(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Result<Json<ServerPatch>, axum::extract::rejection::JsonRejection>,
) -> Response {
    if !crate::auth::is_local_request(peer, &headers) {
        return error(
            StatusCode::FORBIDDEN,
            "network access can only be changed on the computer that runs RustyMFD",
        );
    }
    let body = match body {
        Ok(Json(b)) => b,
        Err(e) => return error(StatusCode::BAD_REQUEST, e.body_text()),
    };
    if body.port == 0 {
        return error(StatusCode::BAD_REQUEST, "the port must be 1 to 65535");
    }
    // Taking the game's port would keep its telemetry service from starting.
    let game_addr = state.config().game_addr.clone();
    if is_local_port(&game_addr, body.port) || is_local_port(&state.hub.addr(), body.port) {
        return error(
            StatusCode::BAD_REQUEST,
            format!("port {} belongs to the game's telemetry service", body.port),
        );
    }
    match crate::listener::set_network(state, body.remote, body.port).await {
        Ok(addr) => Json(json!({ "port": addr.port() })).into_response(),
        Err(e) => error(StatusCode::CONFLICT, format!("{e:#}")),
    }
}

/// Replaces the token, for example after it was seen in a stream. Every other device needs the new
/// one from then on. Only from this computer: another device must not lock everyone else out.
pub async fn replace_token(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    if !crate::auth::is_local_request(peer, &headers) {
        return error(
            StatusCode::FORBIDDEN,
            "the token can only be replaced on the computer that runs RustyMFD",
        );
    }
    state.replace_token();
    tracing::info!("new token: other devices have to connect again with it");
    if let Some(addr) = state.listening.addr() {
        crate::listener::log_addresses(&state, addr);
    }
    StatusCode::NO_CONTENT.into_response()
}

#[derive(Deserialize)]
pub struct PassphraseBody {
    passphrase: String,
    /// Store it in the OS keyring for the next start.
    #[serde(default)]
    remember: bool,
}

pub async fn post_passphrase(
    State(state): State<Arc<AppState>>,
    Json(body): Json<PassphraseBody>,
) -> Response {
    if !matches!(state.mode, Mode::Live) {
        return error(
            StatusCode::CONFLICT,
            "no passphrase is needed during mock or replay",
        );
    }
    let passphrase = match Passphrase::parse(&body.passphrase) {
        Ok(Some(p)) => p,
        Ok(None) => return error(StatusCode::BAD_REQUEST, mfd_core::PASSPHRASE_HINT),
        Err(e) => {
            return error(
                StatusCode::BAD_REQUEST,
                format!("check the passphrase: {e}"),
            );
        }
    };
    // The connection in use, which the command line can set for one run.
    let addr = state.hub.addr();
    let mut warning = None;
    if body.remember {
        let (a, p) = (addr.clone(), body.passphrase.trim().to_owned());
        match tokio::task::spawn_blocking(move || mfd_core::secret::store(&a, &p)).await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                warning = Some(format!("not stored, the system has no usable keyring: {e}"))
            }
            Err(e) => warning = Some(format!("not stored: {e}")),
        }
    }
    state.hub.connect(addr, Some(passphrase));
    Json(json!({ "ok": true, "warning": warning })).into_response()
}

pub async fn delete_passphrase(State(state): State<Arc<AppState>>) -> Response {
    let addr = state.hub.addr();
    match tokio::task::spawn_blocking(move || mfd_core::secret::delete(&addr)).await {
        Ok(Ok(())) => StatusCode::NO_CONTENT.into_response(),
        Ok(Err(e)) => error(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

pub async fn reconnect(State(state): State<Arc<AppState>>) -> StatusCode {
    state.hub.reconnect_now();
    StatusCode::NO_CONTENT
}

/// The updater's status. `can_install` is true only for a request from this computer: the
/// installer runs there, and the app restarts.
pub async fn update_status(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Json<mfd_core::update::UpdateStatus> {
    let local = crate::auth::is_local_request(peer, &headers);
    Json(update_status_for(&state, local))
}

fn update_status_for(state: &AppState, local: bool) -> mfd_core::update::UpdateStatus {
    use mfd_core::update::{InstallKind, UpdateStatus};
    let mut status = state.updater.get().map_or_else(
        || UpdateStatus::new(InstallKind::Unmanaged, false),
        |u| u.status(),
    );
    status.can_install = local && status.install.can_self_update();
    status
}

pub async fn update_check(State(state): State<Arc<AppState>>) -> Response {
    match state.updater.get() {
        Some(u) => {
            u.check();
            StatusCode::ACCEPTED.into_response()
        }
        None => error(
            StatusCode::CONFLICT,
            "updates are not available in this mode",
        ),
    }
}

/// Starts the installation. Only from this computer, and only when a newer version is known.
pub async fn update_install(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    let local = crate::auth::is_local_request(peer, &headers);
    let status = update_status_for(&state, local);
    if !local {
        return error(
            StatusCode::FORBIDDEN,
            "updates can only be installed on the computer that runs RustyMFD",
        );
    }
    if !status.can_install {
        return error(
            StatusCode::CONFLICT,
            "this copy cannot update itself; download the new version instead",
        );
    }
    use mfd_core::update::UpdateState;
    let newer = status
        .latest
        .as_deref()
        .is_some_and(|l| mfd_core::update::is_newer(&status.current, l));
    if !newer {
        return error(StatusCode::CONFLICT, "no update is available");
    }
    if matches!(
        status.state,
        UpdateState::Checking | UpdateState::Downloading { .. } | UpdateState::Installing
    ) {
        return error(StatusCode::CONFLICT, "the updater is busy");
    }
    if let Some(u) = state.updater.get() {
        u.install();
    }
    StatusCode::ACCEPTED.into_response()
}

#[derive(Deserialize)]
pub struct WindowProfile {
    profile: String,
}

/// The app window takes this profile: its size and monitor now, and at the next start (the
/// profile becomes the default). Only from this computer, and only when there is a window.
pub async fn window_profile(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(body): Json<WindowProfile>,
) -> Response {
    if !crate::auth::is_local_request(peer, &headers) {
        return error(
            StatusCode::FORBIDDEN,
            "only the computer that runs RustyMFD can change its window",
        );
    }
    let Some(profile) = state.profiles().get(&body.profile).cloned() else {
        return error(
            StatusCode::BAD_REQUEST,
            format!("unknown profile `{}`", body.profile),
        );
    };
    let Some(apply) = state.window.get().cloned() else {
        return error(StatusCode::NOT_FOUND, "RustyMFD runs without a window");
    };
    state.update_config(|c| c.profile = profile.id.clone());
    apply(crate::WindowCommand::Profile(profile));
    StatusCode::NO_CONTENT.into_response()
}

#[derive(Deserialize)]
pub struct WindowFullscreen {
    fullscreen: bool,
}

/// Borderless fullscreen for the app window, now and at the next start. Only from this computer.
pub async fn window_fullscreen(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Result<Json<WindowFullscreen>, axum::extract::rejection::JsonRejection>,
) -> Response {
    if !crate::auth::is_local_request(peer, &headers) {
        return error(
            StatusCode::FORBIDDEN,
            "only the computer that runs RustyMFD can change its window",
        );
    }
    let body = match body {
        Ok(Json(b)) => b,
        Err(e) => return error(StatusCode::BAD_REQUEST, e.body_text()),
    };
    let Some(apply) = state.window.get().cloned() else {
        return error(StatusCode::NOT_FOUND, "RustyMFD runs without a window");
    };
    state.update_config(|c| c.window.fullscreen = body.fullscreen);
    state
        .window_fullscreen
        .store(body.fullscreen, std::sync::atomic::Ordering::Relaxed);
    apply(crate::WindowCommand::Fullscreen(body.fullscreen));
    StatusCode::NO_CONTENT.into_response()
}

/// The app window, for a request from this computer; else the answer that refuses it.
#[allow(clippy::result_large_err)]
fn own_window(
    state: &AppState,
    peer: SocketAddr,
    headers: &HeaderMap,
) -> Result<crate::WindowHook, Response> {
    if !crate::auth::is_local_request(peer, headers) {
        return Err(error(
            StatusCode::FORBIDDEN,
            "only the computer that runs RustyMFD can change its window",
        ));
    }
    state
        .window
        .get()
        .cloned()
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "RustyMFD runs without a window"))
}

#[derive(Deserialize)]
pub struct WindowTray {
    on_close: Option<OnClose>,
    start_minimized: Option<bool>,
}

/// What closing the app window does, and whether it starts in the tray. Only from this computer.
pub async fn window_tray(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Result<Json<WindowTray>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let apply = match own_window(&state, peer, &headers) {
        Ok(w) => w,
        Err(refused) => return refused,
    };
    let body = match body {
        Ok(Json(b)) => b,
        Err(e) => return error(StatusCode::BAD_REQUEST, e.body_text()),
    };
    state.update_config(|c| {
        if let Some(on_close) = body.on_close {
            c.window.on_close = on_close;
        }
        if let Some(start_minimized) = body.start_minimized {
            c.window.start_minimized = start_minimized;
        }
    });
    apply(crate::WindowCommand::TraySettings);
    StatusCode::NO_CONTENT.into_response()
}

#[derive(Deserialize)]
pub struct WindowOnTop {
    always_on_top: bool,
}

/// Whether the app window stays in front of the others. Only from this computer.
pub async fn window_on_top(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Result<Json<WindowOnTop>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let apply = match own_window(&state, peer, &headers) {
        Ok(w) => w,
        Err(refused) => return refused,
    };
    let on = match body {
        Ok(Json(b)) => b.always_on_top,
        Err(e) => return error(StatusCode::BAD_REQUEST, e.body_text()),
    };
    state.update_config(|c| c.window.always_on_top = on);
    apply(crate::WindowCommand::OnTop(on));
    StatusCode::NO_CONTENT.into_response()
}

#[derive(Deserialize)]
pub struct WindowTapFocus {
    tap_takes_focus: bool,
}

/// Whether taps in the fullscreen window take the focus from the game. Only from this computer.
pub async fn window_tap_focus(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Result<Json<WindowTapFocus>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let apply = match own_window(&state, peer, &headers) {
        Ok(w) => w,
        Err(refused) => return refused,
    };
    let takes = match body {
        Ok(Json(b)) => b.tap_takes_focus,
        Err(e) => return error(StatusCode::BAD_REQUEST, e.body_text()),
    };
    state.update_config(|c| c.window.tap_takes_focus = takes);
    apply(crate::WindowCommand::TapFocus);
    StatusCode::NO_CONTENT.into_response()
}

#[derive(Deserialize)]
pub struct WindowAutostart {
    enabled: bool,
}

/// Whether RustyMFD starts when the user logs in. Only from this computer.
pub async fn window_autostart(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Result<Json<WindowAutostart>, axum::extract::rejection::JsonRejection>,
) -> Response {
    if let Err(refused) = own_window(&state, peer, &headers) {
        return refused;
    }
    let body = match body {
        Ok(Json(b)) => b,
        Err(e) => return error(StatusCode::BAD_REQUEST, e.body_text()),
    };
    let Some(autostart) = state.autostart.get() else {
        return error(StatusCode::NOT_FOUND, "this system has no autostart");
    };
    match autostart.set(body.enabled) {
        Ok(()) => {
            tracing::info!(enabled = body.enabled, "autostart");
            StatusCode::NO_CONTENT.into_response()
        }
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum WindowAction {
    Show,
    Hide,
    Quit,
    Asked,
    Labels {
        show: String,
        quit: String,
    },
    /// The page shows text fields, or no longer.
    Keyboard {
        wanted: bool,
        /// The page has a text field that wants the keyboard only once it is tapped.
        #[serde(default)]
        on_tap: bool,
    },
    /// The page wants the display to stay on, or no longer.
    Awake {
        wanted: bool,
    },
}

/// Shows or hides the app window or ends the program. Only from this computer.
pub async fn window_action(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Result<Json<WindowAction>, axum::extract::rejection::JsonRejection>,
) -> Response {
    use crate::WindowCommand;
    let apply = match own_window(&state, peer, &headers) {
        Ok(w) => w,
        Err(refused) => return refused,
    };
    let command = match body {
        Ok(Json(WindowAction::Show)) => WindowCommand::Show,
        Ok(Json(WindowAction::Hide)) => {
            if !state.window_tray.load(std::sync::atomic::Ordering::Relaxed) {
                return error(StatusCode::CONFLICT, "this system has no tray");
            }
            WindowCommand::Hide
        }
        Ok(Json(WindowAction::Quit)) => WindowCommand::Quit,
        Ok(Json(WindowAction::Keyboard { wanted, on_tap })) => {
            WindowCommand::Keyboard { wanted, on_tap }
        }
        Ok(Json(WindowAction::Awake { wanted })) => WindowCommand::Awake(wanted),
        Ok(Json(WindowAction::Asked)) => WindowCommand::Asked,
        Ok(Json(WindowAction::Labels { show, quit })) => {
            if [&show, &quit].iter().any(|s| s.is_empty() || s.len() > 100) {
                return error(StatusCode::BAD_REQUEST, "a label has 1 to 100 bytes");
            }
            WindowCommand::TrayLabels { show, quit }
        }
        Err(e) => return error(StatusCode::BAD_REQUEST, e.body_text()),
    };
    apply(command);
    StatusCode::NO_CONTENT.into_response()
}

/// The user's panel arrangements of a profile: screen → panel ids. Empty: the designed order.
pub async fn get_layouts(
    State(state): State<Arc<AppState>>,
    Path(profile): Path<String>,
) -> Response {
    if state.profiles().get(&profile).is_none() {
        return error(
            StatusCode::BAD_REQUEST,
            format!("unknown profile `{profile}`"),
        );
    }
    let layouts = state
        .config()
        .layouts
        .get(&profile)
        .cloned()
        .unwrap_or_default();
    Json(layouts).into_response()
}

/// Saves the panel order of one screen for a profile.
pub async fn put_layout(
    State(state): State<Arc<AppState>>,
    Path((profile, screen)): Path<(String, String)>,
    Json(ids): Json<Vec<String>>,
) -> Response {
    if state.profiles().get(&profile).is_none() {
        return error(
            StatusCode::BAD_REQUEST,
            format!("unknown profile `{profile}`"),
        );
    }
    if let Err(e) = mfd_core::config::validate_layout(&screen, &ids) {
        return error(StatusCode::BAD_REQUEST, e);
    }
    state.update_config(|c| {
        c.layouts.entry(profile).or_default().insert(screen, ids);
    });
    StatusCode::NO_CONTENT.into_response()
}

/// Back to the designed panel order of one screen.
pub async fn delete_layout(
    State(state): State<Arc<AppState>>,
    Path((profile, screen)): Path<(String, String)>,
) -> Response {
    state.update_config(|c| {
        if let Some(layouts) = c.layouts.get_mut(&profile) {
            layouts.remove(&screen);
            if layouts.is_empty() {
                c.layouts.remove(&profile);
            }
        }
    });
    StatusCode::NO_CONTENT.into_response()
}

// ---------------------------------------------------------------------------------------------
// Standby screen: weather and launcher

pub async fn get_weather(State(state): State<Arc<AppState>>) -> Response {
    let (location, units) = {
        let config = state.config();
        (config.weather.location.clone(), config.units)
    };
    // Without a place nobody is asked.
    let status = match state.weather.get() {
        Some(source) if !location.is_empty() => source.get(&location),
        _ => mfd_core::weather::WeatherStatus::default(),
    };
    Json(mfd_core::weather::WeatherView::new(location, status, units)).into_response()
}

/// How RSI's services are. Switched off, the status page is not asked.
pub async fn get_rsi_status(State(state): State<Arc<AppState>>) -> Response {
    let show = state.config().rsi_status.show;
    let status = match state.rsi_status.get() {
        Some(source) if show => source.get(),
        _ => mfd_core::rsi_status::RsiStatus::default(),
    };
    Json(mfd_core::rsi_status::RsiStatusView { show, status }).into_response()
}

#[derive(Deserialize)]
pub struct LauncherPatch {
    /// Empty: back to the usual place.
    path: String,
}

/// Sets which program the launcher button starts. Only from this computer: another device must
/// not be able to choose what runs here.
pub async fn put_launcher(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Result<Json<LauncherPatch>, axum::extract::rejection::JsonRejection>,
) -> Response {
    if !crate::auth::is_local_request(peer, &headers) {
        return error(
            StatusCode::FORBIDDEN,
            "the launcher can only be chosen on the computer that runs RustyMFD",
        );
    }
    let path = match body {
        Ok(Json(b)) => mfd_core::launcher::clean_path(&b.path),
        Err(e) => return error(StatusCode::BAD_REQUEST, e.body_text()),
    };
    if !path.is_empty() {
        let file = std::path::PathBuf::from(&path);
        let checked = tokio::task::spawn_blocking(move || mfd_core::launcher::check(&file)).await;
        if let Ok(Err(e)) = checked {
            return error(StatusCode::BAD_REQUEST, e);
        }
    }
    state.update_config(|c| c.launcher.path = path);
    StatusCode::NO_CONTENT.into_response()
}

/// A second tap within this time belongs to the first.
const LAUNCHER_PAUSE: std::time::Duration = std::time::Duration::from_secs(5);

/// Starts the RSI Launcher, for a press of the button on any device with access. The request
/// cannot say what to start.
pub async fn start_launcher(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
) -> Response {
    let Some(start) = state.launcher.get().cloned() else {
        return error(StatusCode::CONFLICT, "this copy cannot start programs");
    };
    let last = || {
        state
            .launcher_started
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    };
    {
        let mut last = last();
        if last.is_some_and(|t| t.elapsed() < LAUNCHER_PAUSE) {
            return StatusCode::NO_CONTENT.into_response();
        }
        *last = Some(std::time::Instant::now());
    }
    let config = state.config().launcher.clone();
    let result = tokio::task::spawn_blocking(move || {
        let path = config
            .locate()
            .map_err(|_| (StatusCode::NOT_FOUND, "launcher not found".to_owned()))?;
        start(&path).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))
    })
    .await
    .unwrap_or_else(|e| Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())));
    match result {
        Ok(()) => {
            tracing::info!(%peer, "RSI Launcher started");
            StatusCode::NO_CONTENT.into_response()
        }
        Err((status, e)) => {
            tracing::warn!(%peer, "cannot start the RSI Launcher: {e}");
            *last() = None;
            error(status, e)
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Game actions

#[derive(Serialize)]
pub struct ActionsInfo {
    /// Switched on in the settings.
    enabled: bool,
    /// This request may switch them (it comes from the computer that runs RustyMFD).
    can_enable: bool,
    /// The game offers actions at all ("Game Telemetry Actions" is on and the game is connected).
    game: bool,
    /// The actions RustyMFD offers that the game accepts now.
    available: Vec<ActionDto>,
    /// The user's favourite emotes; `null`: RustyMFD's own choice.
    emote_favourites: Option<Vec<String>>,
}

#[derive(Serialize)]
pub struct ActionDto {
    name: String,
    holdable: bool,
}

pub async fn get_actions(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Json<ActionsInfo> {
    let game = state.hub.actions();
    let available = game
        .as_deref()
        .map(|g| {
            mfd_core::actions::offered(g)
                .into_iter()
                .map(|a| ActionDto {
                    name: a.action_name.clone(),
                    holdable: a.holdable,
                })
                .collect()
        })
        .unwrap_or_default();
    let config = state.config();
    Json(ActionsInfo {
        enabled: config.actions.enabled,
        can_enable: crate::auth::is_local_request(peer, &headers),
        game: game.is_some_and(|g| !g.is_empty()),
        available,
        emote_favourites: config.emotes.favourites.clone(),
    })
}

#[derive(Deserialize)]
pub struct ActionsSwitch {
    enabled: bool,
}

/// Switches game actions on or off. Only from this computer: once on, every device with the
/// token can trigger actions, so another device must not be able to switch that on.
pub async fn put_actions(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Result<Json<ActionsSwitch>, axum::extract::rejection::JsonRejection>,
) -> Response {
    // Who asks comes first: another device learns nothing from a malformed body.
    if !crate::auth::is_local_request(peer, &headers) {
        return error(
            StatusCode::FORBIDDEN,
            "game actions can only be switched on the computer that runs RustyMFD",
        );
    }
    let body = match body {
        Ok(Json(b)) => b,
        Err(e) => return error(StatusCode::BAD_REQUEST, e.body_text()),
    };
    state.update_config(|c| c.actions.enabled = body.enabled);
    tracing::info!(enabled = body.enabled, "game actions");
    StatusCode::NO_CONTENT.into_response()
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct TriggerBody {
    hold_ms: Option<u32>,
}

/// Triggers one game action the player pressed. Only allowed actions the game offers, only while
/// actions are switched on.
pub async fn trigger_action(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Path(name): Path<String>,
    body: Option<Json<TriggerBody>>,
) -> Response {
    if !state.config().actions.enabled {
        return error(StatusCode::FORBIDDEN, "game actions are switched off");
    }
    let offered = state.hub.actions().and_then(|g| {
        mfd_core::actions::offered(&g)
            .into_iter()
            .find(|a| a.action_name == name)
            .cloned()
    });
    let Some(action) = offered else {
        return error(
            StatusCode::NOT_FOUND,
            format!("the action `{name}` is not available"),
        );
    };
    let Some(link) = state.hub.link() else {
        return error(StatusCode::CONFLICT, "not connected to the game");
    };
    let hold_ms = body
        .and_then(|Json(b)| b.hold_ms)
        .filter(|ms| *ms > 0 && action.holdable)
        .map(|ms| ms.min(mfd_core::actions::MAX_HOLD_MS));
    match mfd_core::actions::trigger(&link, &name, hold_ms).await {
        Ok(status) => {
            let answer = mfd_core::actions::status_word(status);
            tracing::info!(action = %name, ?hold_ms, %peer, answer, "game action");
            Json(json!({ "status": answer })).into_response()
        }
        Err(e) => {
            tracing::warn!(action = %name, %peer, error = %e, "game action not sent");
            error(StatusCode::BAD_GATEWAY, e.to_string())
        }
    }
}
