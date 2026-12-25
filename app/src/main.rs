// Release builds on Windows have no console window in GUI mode; headless mode opens one of its
// own (see `console`).
#![cfg_attr(
    all(windows, feature = "gui", not(debug_assertions)),
    windows_subsystem = "windows"
)]

//! rusty-mfd: Star Citizen telemetry on external displays.
//!
//! One process connects to the game, runs the integrated web server and, unless `--headless`,
//! opens a window that shows the UI in the size of the chosen display profile.

#[cfg(feature = "gui")]
mod autostart;
#[cfg(feature = "gui")]
mod awake;
mod console;
#[cfg(all(windows, feature = "gui"))]
mod foreground;
#[cfg(feature = "gui")]
mod gui;
mod launcher;
mod rsi_status;
#[cfg(all(windows, feature = "gui"))]
mod taskbar;
#[cfg(feature = "gui")]
mod tray;
mod update;
mod weather;

use std::io::IsTerminal;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context as _, bail};
use clap::Parser;
use mfd_core::config::{Config, config_dir};
use mfd_core::hub::Hub;
use mfd_core::mock_scenarios::{SCENARIOS, scenario};
use mfd_core::profiles::ProfileStore;
use mfd_core::{Passphrase, mock};
use mfd_server::{AppState, Mode};

#[derive(Debug, Parser)]
#[command(
    name = "rusty-mfd",
    version,
    about = "RustyMFD: Star Citizen telemetry on external displays (unofficial, non-commercial)"
)]
struct Cli {
    /// Run without a window: only the web server, for browsers and other devices.
    #[arg(long)]
    headless: bool,

    /// Address of the game's telemetry service, host:port. Default: from the config, else
    /// 127.0.0.1:2942.
    #[arg(long, env = "RUSTY_MFD_GAME", value_name = "HOST:PORT")]
    game: Option<String>,

    /// Address the web server listens on. 0.0.0.0 makes it reachable from other devices, which
    /// then need the token.
    #[arg(long, value_name = "IP")]
    bind: Option<IpAddr>,

    /// Port of the web server. Default: 2943.
    #[arg(long, value_name = "PORT")]
    http_port: Option<u16>,

    /// Display profile id for the window (see --list-profiles). With --headless, the default
    /// profile for browsers instead, for this run (a browser can still pick another).
    #[arg(long, value_name = "ID")]
    profile: Option<String>,

    /// Monitor for the window: index or part of its name (see --list-monitors). Default: the
    /// monitor whose resolution matches the profile.
    #[arg(long, value_name = "INDEX|NAME")]
    monitor: Option<String>,

    /// Borderless fullscreen on the chosen monitor.
    #[arg(long)]
    fullscreen: bool,

    /// Start in the system tray, without showing the window (if the system has a tray).
    #[arg(long, conflicts_with = "headless")]
    minimized: bool,

    /// Read the game passphrase from the first line of stdin, without storing it.
    #[arg(long)]
    passphrase_stdin: bool,

    /// Write every received frame to a capture file, for --replay. The start date and time are
    /// added to the name (session.sccap becomes session-2026-12-21_13-10-05.sccap), so a new
    /// recording never replaces an old one. Without FILE: session.sccap.
    #[arg(long, value_name = "FILE", num_args = 0..=1, default_missing_value = "session.sccap")]
    record: Option<PathBuf>,

    /// Replay a capture file instead of connecting to the game.
    #[arg(long, value_name = "FILE", conflicts_with_all = ["mock", "game"])]
    replay: Option<PathBuf>,

    /// Start the replay this many seconds into the capture (frames are 1/20 s apart).
    #[arg(long, value_name = "SECONDS", requires = "replay", default_value_t = 0)]
    replay_skip: u32,

    /// Generate telemetry instead of connecting to the game.
    #[arg(long, value_name = "SCENARIO", value_parser = clap::builder::PossibleValuesParser::new(SCENARIOS), conflicts_with = "game")]
    mock: Option<String>,

    /// Config file. Default: <config dir>/rusty-mfd/config.toml.
    #[arg(long, value_name = "FILE")]
    config: Option<PathBuf>,

    /// Print the display profiles and exit.
    #[arg(long)]
    list_profiles: bool,

    /// Print the monitors and exit.
    #[cfg(feature = "gui")]
    #[arg(long)]
    list_monitors: bool,

    /// Ask the running game which actions it lets clients trigger, print them and exit. Needs
    /// the passphrase (keyring, RUSTY_MFD_PASSPHRASE or --passphrase-stdin) and "Game Telemetry
    /// Actions" set to Yes in the game. Triggers nothing.
    #[arg(long)]
    list_actions: bool,
}

impl Cli {
    /// Starts the services without a window (not one of the options that print and exit).
    fn runs_headless(&self) -> bool {
        #[cfg(feature = "gui")]
        let list_monitors = self.list_monitors;
        #[cfg(not(feature = "gui"))]
        let list_monitors = false;
        self.headless && !(self.list_profiles || self.list_actions || list_monitors)
    }
}

/// Everything the window needs once the services run.
pub struct Started {
    pub state: Arc<AppState>,
    pub server_addr: SocketAddr,
    pub profile_id: String,
    pub monitor: Option<String>,
    pub fullscreen: bool,
    /// Start in the system tray.
    pub minimized: bool,
    pub updater: Arc<update::AppUpdater>,
    /// Keeps the mock or replay server alive.
    _mock: Option<mock::MockServer>,
}

impl Started {
    /// The URL the window opens. A loopback URL needs no token.
    #[must_use]
    pub fn ui_url(&self) -> String {
        let ip = self.server_addr.ip();
        let (host, token) = if ip.is_unspecified() || ip.is_loopback() {
            (IpAddr::from([127, 0, 0, 1]), None)
        } else {
            (ip, Some(self.state.token()))
        };
        // `app=1`: the page runs in the app window, so a profile chosen there resizes it.
        let mut url = format!(
            "http://{}/?profile={}&app=1",
            SocketAddr::new(host, self.server_addr.port()),
            self.profile_id
        );
        if let Some(t) = token {
            url.push_str("&token=");
            url.push_str(&t);
        }
        url
    }
}

fn init_logging() {
    use tracing_subscriber::EnvFilter;
    let filter = EnvFilter::try_from_env("RUSTY_MFD_LOG")
        .unwrap_or_else(|_| EnvFilter::new("info,tao=warn,wry=warn,tonic=warn,h2=warn,hyper=warn"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_ansi(std::io::stderr().is_terminal())
        .with_writer(std::io::stderr)
        .init();
}

/// The passphrase from stdin, the environment or the OS keyring, in that order.
fn read_passphrase(from_stdin: bool, addr: &str) -> anyhow::Result<Option<Passphrase>> {
    let text = if from_stdin {
        let mut line = String::new();
        std::io::stdin()
            .read_line(&mut line)
            .context("reading the passphrase from stdin")?;
        Some(line)
    } else if let Ok(env) = std::env::var("RUSTY_MFD_PASSPHRASE") {
        Some(env)
    } else {
        mfd_core::secret::load(addr)
    };
    match text {
        None => Ok(None),
        Some(t) => Passphrase::parse(&t).map_err(|e| anyhow::anyhow!("invalid passphrase: {e}")),
    }
}

/// If RustyMFD already runs at `bind` with a window (perhaps in the tray), brings that window to
/// the front.
async fn show_running(bind: SocketAddr) -> bool {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    if bind.port() == 0 || tokio::net::TcpListener::bind(bind).await.is_ok() {
        return false;
    }
    #[cfg(windows)]
    // SAFETY: no pointers. Lets the running program take the foreground, which Windows grants
    // only to the program the user just started.
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};
        AllowSetForegroundWindow(ASFW_ANY);
    }
    let ask = async {
        let addr = SocketAddr::from(([127, 0, 0, 1], bind.port()));
        let mut stream = tokio::net::TcpStream::connect(addr).await?;
        let body = r#"{"action":"show"}"#;
        let request = format!(
            "POST /api/window/action HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\n\
             Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(request.as_bytes()).await?;
        let mut status = [0; 12];
        stream.read_exact(&mut status).await?;
        std::io::Result::Ok(status.ends_with(b" 204"))
    };
    matches!(
        tokio::time::timeout(Duration::from_secs(3), ask).await,
        Ok(Ok(true))
    )
}

/// Connects to the source, starts the web server. Runs inside the tokio runtime. `None`: it
/// already runs, and its window is shown.
async fn start(cli: &Cli) -> anyhow::Result<Option<Started>> {
    let config_path = match &cli.config {
        Some(p) => p.clone(),
        None => config_dir()
            .context("no config directory on this system")?
            .join("config.toml"),
    };
    let config = Config::load_or_init(&config_path)?;
    tracing::info!(path = %config_path.display(), "config");

    // CLI overrides apply to this run only; they never reach the saved config.
    let bind = SocketAddr::new(
        cli.bind.unwrap_or(config.server.bind),
        cli.http_port.unwrap_or(config.server.port),
    );
    let has_window = cfg!(feature = "gui") && !cli.headless;
    let restarted = std::env::var_os(update::RESTARTED_ENV).is_some();
    let own_source = cli.mock.is_some() || cli.replay.is_some() || cli.record.is_some();
    if has_window && !restarted && !own_source && show_running(bind).await {
        tracing::info!("RustyMFD already runs; showing its window");
        return Ok(None);
    }

    let record = cli.record.as_deref().map(dated);
    if let Some(path) = &record {
        tracing::info!(path = %path.display(), "recording");
    }
    let hub = Hub::new(record);
    let (mode, mock_server) = if let Some(name) = &cli.mock {
        let frames = scenario(name).context("unknown scenario")?;
        let server = mock::MockServer::builder()
            .frames(frames)
            .interval(Duration::from_millis(50))
            .end_stream()
            .list_actions(mock::ListActions::Ok(mfd_core::actions::mock_list()))
            .start()
            .await;
        hub.connect(server.addr().to_string(), None);
        tracing::info!(scenario = %name, "mock telemetry");
        (Mode::Mock(name.clone()), Some(server))
    } else if let Some(path) = &cli.replay {
        if !path.is_file() {
            bail!("capture file {} not found", path.display());
        }
        let frames = mock::capture::read_file(path)
            .with_context(|| format!("reading the capture {}", path.display()))?;
        let total = frames.len();
        let skip = (cli.replay_skip as usize * 20).min(total.saturating_sub(1));
        let server = mock::MockServer::builder()
            .frames(frames.into_iter().skip(skip))
            .interval(Duration::from_millis(50))
            .list_actions(mock::ListActions::Ok(mfd_core::actions::mock_list()))
            .start()
            .await;
        hub.connect(server.addr().to_string(), None);
        tracing::info!(file = %path.display(), frames = total, skipped = skip, "replaying capture");
        (Mode::Replay(path.display().to_string()), Some(server))
    } else {
        let addr = cli.game.clone().unwrap_or_else(|| config.game_addr.clone());
        let passphrase = {
            let addr = addr.clone();
            let from_stdin = cli.passphrase_stdin;
            // stdin and the keyring (D-Bus) block; keep them off the async workers.
            tokio::task::spawn_blocking(move || read_passphrase(from_stdin, &addr)).await??
        };
        if passphrase.is_none() {
            tracing::warn!("no passphrase yet: enter it in the settings of the UI");
        }
        hub.connect(addr, passphrase);
        (Mode::Live, None)
    };

    let profile_id = match &cli.profile {
        Some(id) => {
            let store = ProfileStore::load(
                mfd_core::config::user_profiles_dir().as_deref(),
                config.custom_profile.clone(),
            );
            if store.get(id).is_none() {
                bail!("unknown profile `{id}`; see --list-profiles");
            }
            id.clone()
        }
        None => config.profile.clone(),
    };
    let monitor = cli
        .monitor
        .clone()
        .or_else(|| config.window.monitor.clone());
    let fullscreen = cli.fullscreen || config.window.fullscreen;
    // After an update the user expects to see the new version.
    let minimized = (cli.minimized || config.window.start_minimized) && !restarted;

    let checks = config.updates.check;
    let state = Arc::new(AppState::new(hub, mode, config, Some(config_path)));
    // Without a window, --profile is the browsers' default for this run (not saved).
    if (cli.headless || cfg!(not(feature = "gui"))) && cli.profile.is_some() {
        state.set_profile_override(Some(profile_id.clone()));
        tracing::info!(profile = %profile_id, "default profile for browsers");
    }
    // The installer and the AppImage update through the window; without one they get the
    // hint. A portable copy replaces its program file itself, with or without a window.
    let install = match mfd_core::update::InstallKind::detect() {
        mfd_core::update::InstallKind::WindowsInstaller
        | mfd_core::update::InstallKind::AppImage
            if cli.headless || cfg!(not(feature = "gui")) =>
        {
            mfd_core::update::InstallKind::Unmanaged
        }
        kind => kind,
    };
    let updater = update::AppUpdater::start(&tokio::runtime::Handle::current(), install, checks);
    let _ = state.updater.set(updater.clone());
    let _ = state
        .weather
        .set(weather::Weather::new(&tokio::runtime::Handle::current()));
    let _ = state.rsi_status.set(rsi_status::StatusPage::new(
        &tokio::runtime::Handle::current(),
    ));
    let _ = state.launcher.set(Arc::new(launcher::start));
    #[cfg(feature = "gui")]
    if has_window && let Some(autostart) = autostart::Autostart::new(cli.config.as_deref()) {
        autostart.repair();
        let _ = state.autostart.set(Arc::new(autostart));
    }
    let server = match start_server(&state, bind).await {
        // With a window, a taken port is no dead end: the settings offer to choose another.
        Err(e) if has_window && port_taken(&e) => {
            tracing::error!("{e:#}; using a free port for this computer only");
            let server = start_server(&state, SocketAddr::from(([127, 0, 0, 1], 0))).await?;
            state.listening.set_unavailable(Some(bind));
            server
        }
        result => result?,
    };
    mfd_server::listener::log_addresses(&state, server.addr);
    if !has_window {
        tracing::info!(
            "settings, also for other devices and game actions: open the UI address above in a \
             browser on this computer"
        );
        if server.addr.ip().is_loopback() {
            tracing::info!(
                "only this computer can connect; allow other devices in the settings or start \
                 with --bind 0.0.0.0"
            );
        }
        tracing::info!("press Ctrl+C to stop");
    }

    Ok(Some(Started {
        state,
        server_addr: server.addr,
        profile_id,
        monitor,
        fullscreen,
        minimized,
        updater,
        _mock: mock_server,
    }))
}

/// True if the web server could not start because its port is taken or reserved.
fn port_taken(e: &anyhow::Error) -> bool {
    use std::io::ErrorKind::{AddrInUse, PermissionDenied};
    e.downcast_ref::<std::io::Error>()
        .is_some_and(|e| matches!(e.kind(), AddrInUse | PermissionDenied))
}

/// Starts the web server. Right after an update the old process may still hold the port for a
/// moment: then keep trying for a few seconds.
async fn start_server(
    state: &Arc<AppState>,
    bind: SocketAddr,
) -> anyhow::Result<mfd_server::Server> {
    let patient = std::env::var_os(update::RESTARTED_ENV).is_some();
    let mut tries = 0;
    loop {
        match mfd_server::start(state.clone(), bind).await {
            Ok(server) => return Ok(server),
            Err(e) if patient && tries < 40 => {
                tries += 1;
                tracing::debug!("waiting for the previous version to free the port: {e:#}");
                tokio::time::sleep(Duration::from_millis(250)).await;
            }
            Err(e) => return Err(e),
        }
    }
}

/// Prints the game's triggerable actions by category. Only lists them: nothing is triggered.
async fn list_actions(cli: &Cli) -> anyhow::Result<()> {
    let config_path = match &cli.config {
        Some(p) => p.clone(),
        None => config_dir()
            .context("no config directory on this system")?
            .join("config.toml"),
    };
    let config = Config::load_or_init(&config_path)?;
    let addr = cli.game.clone().unwrap_or(config.game_addr);
    let passphrase = {
        let (addr, stdin) = (addr.clone(), cli.passphrase_stdin);
        tokio::task::spawn_blocking(move || read_passphrase(stdin, &addr)).await??
    };
    let mut actions = mfd_core::actions::list(&addr, passphrase.as_ref())
        .await
        .with_context(|| format!("asking the game at {addr} for its actions"))?;
    actions.sort_by(|a, b| (&a.category, &a.action_name).cmp(&(&b.category, &b.action_name)));
    let mut category = None;
    for a in &actions {
        if category != Some(&a.category) {
            category = Some(&a.category);
            println!("\n[{}]", a.category);
        }
        println!(
            "  {}{}",
            a.action_name,
            if a.holdable { "  (holdable)" } else { "" }
        );
    }
    println!("\n{} actions", actions.len());
    if actions.is_empty() {
        println!("None: set Game Telemetry Actions to Yes in the game's options.");
    }
    Ok(())
}

fn list_profiles(cli: &Cli) -> anyhow::Result<()> {
    let config = match &cli.config {
        Some(p) => Config::load_or_init(p)?,
        None => config_dir()
            .map(|d| Config::load_or_init(&d.join("config.toml")))
            .transpose()?
            .unwrap_or_default(),
    };
    let store = ProfileStore::load(
        mfd_core::config::user_profiles_dir().as_deref(),
        config.custom_profile,
    );
    println!(
        "{:<24} {:>11}  {:<6} {:<9} {:<12} name",
        "id", "size", "touch", "layout", "density"
    );
    for e in store.entries() {
        let p = &e.profile;
        println!(
            "{:<24} {:>11}  {:<6} {:<9} {:<12} {}{}",
            p.id,
            format!("{}x{}", p.width, p.height),
            if p.touch { "yes" } else { "no" },
            serde_json::to_value(p.layout)?.as_str().unwrap_or(""),
            serde_json::to_value(p.density)?.as_str().unwrap_or(""),
            p.name,
            if p.id == config.profile {
                "  (default)"
            } else {
                ""
            },
        );
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::try_parse();
    let headless = cli.as_ref().is_ok_and(Cli::runs_headless);
    let own_console = headless && console::open_own();
    let readable = own_console || console::attach_to_parent();
    let cli = cli.unwrap_or_else(|e| e.exit());
    init_logging();
    let result = run(&cli);
    if own_console && let Err(e) = &result {
        // The console closes with the program: leave time to read why it stopped.
        eprintln!("\nError: {e:?}\n\nPress Enter to close.");
        let _ = std::io::stdin().read_line(&mut String::new());
        std::process::exit(1);
    }
    if !readable && let Err(e) = &result {
        console::show_error(&format!("{e:#}"));
    }
    result
}

fn run(cli: &Cli) -> anyhow::Result<()> {
    if cli.list_profiles {
        return list_profiles(cli);
    }
    #[cfg(feature = "gui")]
    if cli.list_monitors {
        return gui::list_monitors();
    }

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    if cli.list_actions {
        return runtime.block_on(list_actions(cli));
    }
    let Some(started) = runtime.block_on(start(cli))? else {
        return Ok(());
    };

    #[cfg(feature = "gui")]
    if !cli.headless {
        return gui::run(runtime, started);
    }
    #[cfg(not(feature = "gui"))]
    if !cli.headless {
        tracing::info!("built without the `gui` feature: running headless");
    }

    runtime.block_on(async {
        stop_requested().await;
        tracing::info!("stopping");
        started.state.hub.disconnect();
    });
    Ok(())
}

/// Waits for Ctrl+C, the closing of the console window or, on Linux, a polite `kill`.
async fn stop_requested() {
    #[cfg(windows)]
    let closed = async {
        match tokio::signal::windows::ctrl_close() {
            Ok(mut s) => s.recv().await,
            Err(_) => std::future::pending().await,
        }
    };
    #[cfg(unix)]
    let closed = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut s) => s.recv().await,
            Err(_) => std::future::pending().await,
        }
    };
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = closed => {}
    }
}

/// `dir/name.ext` becomes `dir/name-YYYY-MM-DD_HH-MM-SS.ext`, in local time.
fn dated(path: &std::path::Path) -> PathBuf {
    let stamp = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S");
    let stem = path
        .file_stem()
        .map_or_else(|| "session".into(), |s| s.to_string_lossy());
    let name = match path.extension() {
        Some(ext) => format!("{stem}-{stamp}.{}", ext.to_string_lossy()),
        None => format!("{stem}-{stamp}.sccap"),
    };
    path.with_file_name(name)
}
