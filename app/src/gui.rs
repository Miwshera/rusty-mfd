//! The Tauri window. It loads the UI from the integrated web server, so the window and every
//! browser show the same thing, and places itself on the display the profile describes.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};

use anyhow::Context as _;
use mfd_core::config::{MonitorRef, OnClose};
use mfd_core::profiles::DisplayProfile;
use tauri::{
    Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

use crate::Started;
use crate::tray::{self, Tray};
use mfd_server::{AppState, WindowCommand};

fn describe(i: usize, m: &Monitor) -> String {
    let (size, pos) = (m.size(), m.position());
    format!(
        "{i}: {:<28} {}x{} at {},{}  scale {}",
        m.name().map_or("(unnamed)", String::as_str),
        size.width,
        size.height,
        pos.x,
        pos.y,
        m.scale_factor()
    )
}

fn monitor_ref(m: &Monitor) -> MonitorRef {
    MonitorRef {
        name: m.name().cloned().unwrap_or_default(),
        x: m.position().x,
        y: m.position().y,
        width: m.size().width,
        height: m.size().height,
    }
}

/// The remembered monitor, if it is still connected: same name and size, else same place and size.
fn find_last<'a>(monitors: &'a [Monitor], last: &MonitorRef) -> Option<&'a Monitor> {
    let size = |m: &Monitor| (m.size().width, m.size().height) == (last.width, last.height);
    monitors
        .iter()
        .find(|m| size(m) && m.name().is_some_and(|n| *n == last.name))
        .or_else(|| {
            monitors
                .iter()
                .find(|m| size(m) && (m.position().x, m.position().y) == (last.x, last.y))
        })
}

/// Picks the monitor: `--monitor` (index or part of the name), else one whose resolution matches
/// the profile (preferring a secondary display), else `current` (the window's monitor, when the
/// profile changes while it runs), else `last` (where the window was closed), else the primary one.
fn choose<'a>(
    monitors: &'a [Monitor],
    primary: Option<&Monitor>,
    current: Option<&Monitor>,
    last: Option<&MonitorRef>,
    wanted: Option<&str>,
    profile: &DisplayProfile,
) -> Option<&'a Monitor> {
    if let Some(wanted) = wanted {
        let found = wanted
            .parse::<usize>()
            .ok()
            .and_then(|i| monitors.get(i))
            .or_else(|| {
                let w = wanted.to_lowercase();
                monitors
                    .iter()
                    .find(|m| m.name().is_some_and(|n| n.to_lowercase().contains(&w)))
            });
        if found.is_none() {
            tracing::warn!(monitor = wanted, "monitor not found; see --list-monitors");
        }
        return found;
    }
    let same = |a: &Monitor, b: &Monitor| a.name() == b.name() && a.position() == b.position();
    let is_primary = |m: &Monitor| primary.is_some_and(|p| same(p, m));
    let fits = |m: &&Monitor| {
        let s = m.size();
        (s.width, s.height) == (profile.width, profile.height)
            || (s.width, s.height) == (profile.height, profile.width)
    };
    monitors
        .iter()
        .filter(fits)
        .min_by_key(|m| is_primary(m))
        .or_else(|| current.and_then(|c| monitors.iter().find(|m| same(c, m))))
        .or_else(|| last.and_then(|l| find_last(monitors, l)))
        .or_else(|| monitors.iter().find(|m| is_primary(m)))
}

/// Gives the window the profile's size on the monitor that fits it: at startup, and again
/// whenever the profile is changed in the window's settings (`running`). A running window stays
/// on its monitor and where it is, unless another monitor has exactly the profile's size.
fn place(
    window: &WebviewWindow,
    last_monitor: Option<&MonitorRef>,
    wanted_monitor: Option<&str>,
    fullscreen: bool,
    profile: &DisplayProfile,
    running: bool,
) -> anyhow::Result<()> {
    let monitors = window.available_monitors()?;
    let primary = window.primary_monitor()?;
    let current = if running {
        window.current_monitor()?
    } else {
        None
    };
    let chosen = choose(
        &monitors,
        primary.as_ref(),
        current.as_ref(),
        last_monitor,
        wanted_monitor,
        profile,
    );
    let Some(monitor) = chosen else {
        if window.is_maximized()? {
            window.unmaximize()?;
        }
        window.set_size(PhysicalSize::new(profile.width, profile.height))?;
        return Ok(());
    };
    tracing::info!(
        "window on monitor {}",
        monitor.name().map_or("(unnamed)", String::as_str)
    );
    let stays = current
        .as_ref()
        .is_some_and(|c| c.name() == monitor.name() && c.position() == monitor.position());
    if !stays {
        let pos = monitor.position();
        window.set_position(PhysicalPosition::new(pos.x, pos.y))?;
    }
    if fullscreen {
        cover(window, monitor)?;
    } else if profile.fill {
        // An ordinary monitor: use it, but leave the taskbar visible.
        window.maximize()?;
    } else if profile.width >= monitor.size().width || profile.height >= monitor.size().height {
        // As large as the monitor or larger: the frame would push the content off the screen.
        // Use the monitor instead; the UI scales the profile's canvas to fit.
        window.maximize()?;
    } else {
        // A fixed size: exactly the profile's pixels (a maximized window would ignore them).
        if window.is_maximized()? {
            window.unmaximize()?;
        }
        window.set_size(PhysicalSize::new(profile.width, profile.height))?;
    }
    Ok(())
}

/// The app window with its tray icon. Its methods run on the main thread.
struct AppWindow {
    window: WebviewWindow,
    state: Arc<AppState>,
    /// `--monitor` or the one in the config.
    monitor: Option<String>,
    /// The profile the window shows.
    shown: Mutex<DisplayProfile>,
    tray: Mutex<Option<Tray>>,
    /// Out of sight, in the tray.
    hidden: AtomicBool,
    /// The window has its size and place. Moving or maximizing a hidden window can make it
    /// appear, so that waits until it is shown.
    placed: AtomicBool,
    /// The page was told to ask what closing should do and has not answered yet.
    asking: AtomicBool,
}

fn warn<T>(what: &str, result: tauri::Result<T>) {
    if let Err(e) = result {
        tracing::warn!("cannot {what}: {e}");
    }
}

impl AppWindow {
    fn shown(&self) -> DisplayProfile {
        self.shown
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Makes sure there is a tray icon to come back with. False if the system has no tray.
    fn ensure_tray(self: &Arc<Self>) -> bool {
        let mut tray = self.tray.lock().unwrap_or_else(PoisonError::into_inner);
        let mut ready = tray::available();
        if ready && tray.is_none() {
            let me = Arc::downgrade(self);
            let created = Tray::new(self.window.app_handle(), move |request| {
                if let Some(me) = me.upgrade() {
                    match request {
                        tray::Request::Show => me.show(),
                        tray::Request::Quit => me.quit(),
                    }
                }
            });
            match created {
                Ok(t) => *tray = Some(t),
                Err(e) => {
                    tracing::warn!("cannot create the tray icon: {e}");
                    ready = false;
                }
            }
        }
        self.state.window_tray.store(ready, Ordering::Relaxed);
        ready
    }

    /// The icon shows while the window is hidden, and always for those who use the tray.
    fn update_tray(&self) {
        let visible = self.hidden.load(Ordering::Relaxed) || {
            let config = self.state.config();
            config.window.on_close == OnClose::Tray || config.window.start_minimized
        };
        if let Some(tray) = &*self.tray.lock().unwrap_or_else(PoisonError::into_inner) {
            warn("update the tray icon", tray.set_visible(visible));
        }
    }

    /// Tells the page whether it can be seen: hidden, it makes no alarm sounds.
    fn tell_page(&self) {
        let hidden = self.hidden.load(Ordering::Relaxed);
        warn(
            "reach the page",
            self.window
                .eval(format!("window.rustyMfdHidden = {hidden}")),
        );
    }

    fn place(&self, last_monitor: Option<&MonitorRef>, running: bool) {
        let fullscreen = self.state.window_fullscreen.load(Ordering::Relaxed);
        if let Err(e) = place(
            &self.window,
            last_monitor,
            self.monitor.as_deref(),
            fullscreen,
            &self.shown(),
            running,
        ) {
            tracing::warn!("cannot place the window: {e}");
        }
    }

    fn show(&self) {
        if !self.placed.swap(true, Ordering::Relaxed) {
            let fullscreen = self.state.window_fullscreen.load(Ordering::Relaxed);
            warn("change the frame", self.window.set_decorations(!fullscreen));
            let last = self.state.config().window.last_monitor.clone();
            self.place(last.as_ref(), false);
        }
        warn("show the window", self.window.show());
        warn("restore the window", self.window.unminimize());
        warn("focus the window", self.window.set_focus());
        self.hidden.store(false, Ordering::Relaxed);
        self.update_tray();
        self.tell_page();
    }

    fn hide(self: &Arc<Self>) {
        if !self.ensure_tray() {
            tracing::warn!("no system tray: the window stays");
            return;
        }
        self.remember_monitor();
        self.hidden.store(true, Ordering::Relaxed);
        self.update_tray();
        warn("hide the window", self.window.hide());
        self.tell_page();
        tracing::info!("window hidden in the tray");
    }

    fn quit(&self) {
        if !self.hidden.load(Ordering::Relaxed) {
            self.remember_monitor();
        }
        self.window.app_handle().exit(0);
    }

    /// Remembers the monitor the window is on: it opens there next time.
    fn remember_monitor(&self) {
        if let Ok(Some(m)) = self.window.current_monitor() {
            let seen = monitor_ref(&m);
            if self.state.config().window.last_monitor.as_ref() != Some(&seen) {
                tracing::info!(monitor = %seen.name, "remembering the window's monitor");
                self.state
                    .update_config(|c| c.window.last_monitor = Some(seen));
            }
        }
    }

    /// The user closes the window. True if it really closes, which ends the program.
    fn close_requested(self: &Arc<Self>) -> bool {
        self.remember_monitor();
        let on_close = self.state.config().window.on_close;
        if on_close == OnClose::Quit || !self.ensure_tray() {
            return true;
        }
        if on_close == OnClose::Tray {
            self.hide();
            return false;
        }
        // Still no sign of the page since the last attempt: do not lock the user in.
        if self.asking.swap(true, Ordering::Relaxed) {
            return true;
        }
        let ask = "window.dispatchEvent(new Event('rusty-mfd:close'))";
        self.window.eval(ask).is_err()
    }

    fn run(self: &Arc<Self>, command: WindowCommand) {
        match command {
            WindowCommand::Profile(p) => {
                let title = format!("RustyMFD · {}", p.name);
                *self.shown.lock().unwrap_or_else(PoisonError::into_inner) = p;
                warn("set the window title", self.window.set_title(&title));
                self.replace();
            }
            WindowCommand::Fullscreen(on) => {
                if self.hidden.load(Ordering::Relaxed) {
                    self.placed.store(false, Ordering::Relaxed);
                    return;
                }
                warn("switch fullscreen", set_fullscreen(&self.window, on));
                if !on {
                    self.replace();
                }
            }
            WindowCommand::Show => self.show(),
            WindowCommand::Hide => self.hide(),
            WindowCommand::Quit => self.quit(),
            WindowCommand::Asked => self.asking.store(false, Ordering::Relaxed),
            WindowCommand::TrayLabels { show, quit } => {
                if let Some(tray) = &*self.tray.lock().unwrap_or_else(PoisonError::into_inner) {
                    warn("name the tray menu", tray.set_labels(&show, &quit));
                }
            }
            WindowCommand::TraySettings => self.update_tray(),
        }
    }

    /// Gives the running window the size of its profile, now or when it is shown again.
    fn replace(&self) {
        if self.hidden.load(Ordering::Relaxed) {
            self.placed.store(false, Ordering::Relaxed);
        } else {
            self.place(None, true);
        }
    }
}

pub fn run(runtime: tokio::runtime::Runtime, started: Started) -> anyhow::Result<()> {
    // Tauri and our services share one tokio runtime.
    tauri::async_runtime::set(runtime.handle().clone());
    let url: tauri::Url = started.ui_url().parse().context("UI URL")?;
    let profile = started.state.profile_or_default(Some(&started.profile_id));
    tracing::info!(profile = %profile.id, "{}x{}", profile.width, profile.height);

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(move |app| {
            started.updater.attach(app.handle().clone());
            // Known once the window exists; a loaded page then learns whether it is visible.
            let loaded: Arc<OnceLock<Weak<AppWindow>>> = Arc::default();
            let on_load = loaded.clone();
            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title(format!("RustyMFD · {}", profile.name))
                .inner_size(f64::from(profile.width), f64::from(profile.height))
                .decorations(!started.fullscreen)
                .visible(false)
                .on_new_window(|url, _| {
                    open_project_page(&url);
                    tauri::webview::NewWindowResponse::Deny
                })
                .on_page_load(move |_, page| {
                    if page.event() == tauri::webview::PageLoadEvent::Finished
                        && let Some(me) = on_load.get().and_then(Weak::upgrade)
                    {
                        me.tell_page();
                    }
                })
                .build()?;
            started
                .state
                .window_fullscreen
                .store(started.fullscreen, Ordering::Relaxed);
            let me = Arc::new(AppWindow {
                window: window.clone(),
                state: started.state.clone(),
                monitor: started.monitor.clone(),
                shown: Mutex::new(profile),
                tray: Mutex::new(None),
                hidden: AtomicBool::new(true),
                placed: AtomicBool::new(false),
                asking: AtomicBool::new(false),
            });
            let _ = loaded.set(Arc::downgrade(&me));

            // The settings and a second start of the program reach the window through the server.
            let target = me.clone();
            let hook: mfd_server::WindowHook = Arc::new(move |command: WindowCommand| {
                let me = target.clone();
                let result = target.window.run_on_main_thread(move || me.run(command));
                warn("reach the window", result);
            });
            let _ = started.state.window.set(hook);
            let closing = me.clone();
            window.on_window_event(move |event| {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event
                    && !closing.close_requested()
                {
                    api.prevent_close();
                }
            });

            let tray = me.ensure_tray();
            if started.minimized && tray {
                me.update_tray();
                tracing::info!("started in the tray");
            } else {
                if started.minimized {
                    tracing::warn!("no system tray: showing the window");
                }
                me.show();
            }
            // The services must outlive the window.
            app.manage(started);
            Ok(())
        })
        .build(tauri::generate_context!())
        .context("cannot start the window; on Linux, install the WebKitGTK 4.1 runtime or use --headless")?;

    app.run(|handle, event| {
        if let tauri::RunEvent::Exit = event
            && let Some(started) = tauri::Manager::try_state::<Started>(handle)
        {
            started.state.hub.disconnect();
        }
    });
    drop(runtime);
    Ok(())
}

/// "Fullscreen": a borderless window exactly over the monitor. Not the system's fullscreen: on
/// Windows that hid the mouse pointer over the window and left frozen copies of it behind.
fn cover(window: &WebviewWindow, monitor: &Monitor) -> tauri::Result<()> {
    if window.is_maximized()? {
        window.unmaximize()?;
    }
    window.set_decorations(false)?;
    let (pos, size) = (monitor.position(), monitor.size());
    window.set_position(PhysicalPosition::new(pos.x, pos.y))?;
    window.set_size(PhysicalSize::new(size.width, size.height))
}

/// Borderless over the window's monitor, or back to a framed window (`place` then sizes it).
fn set_fullscreen(window: &WebviewWindow, on: bool) -> tauri::Result<()> {
    if on {
        if let Some(monitor) = window.current_monitor()? {
            cover(window, &monitor)?;
        }
        Ok(())
    } else {
        window.set_decorations(true)
    }
}

/// Links with `target="_blank"` ("What's new", "Download") open in the system browser, but only
/// the project's own GitHub pages: the window never opens other sites.
fn open_project_page(url: &tauri::Url) {
    const PREFIX: &str = "https://github.com/Miwshera/rusty-mfd/";
    if url.as_str().starts_with(PREFIX) && url.username().is_empty() {
        if let Err(e) = open::that_detached(url.as_str()) {
            tracing::warn!("cannot open {url}: {e}");
        }
    } else {
        tracing::warn!("blocked opening {url}");
    }
}

pub fn list_monitors() -> anyhow::Result<()> {
    let app = tauri::Builder::default()
        .build(tauri::generate_context!())
        .context("cannot list monitors without a display")?;
    let monitors = app.available_monitors()?;
    let primary = app.primary_monitor()?;
    for (i, m) in monitors.iter().enumerate() {
        let star = primary
            .as_ref()
            .is_some_and(|p| p.name() == m.name() && p.position() == m.position());
        println!(
            "{}{}",
            describe(i, m),
            if star { "  (primary)" } else { "" }
        );
    }
    Ok(())
}
