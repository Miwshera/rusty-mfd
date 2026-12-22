//! The Tauri window. It loads the UI from the integrated web server, so the window and every
//! browser show the same thing, and places itself on the display the profile describes.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use anyhow::Context as _;
use mfd_core::config::MonitorRef;
use mfd_core::profiles::DisplayProfile;
use tauri::{
    Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

use crate::Started;
use mfd_server::WindowCommand;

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
            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title(format!("RustyMFD · {}", profile.name))
                .inner_size(f64::from(profile.width), f64::from(profile.height))
                .decorations(!started.fullscreen)
                .visible(false)
                .on_new_window(|url, _| {
                    open_project_page(&url);
                    tauri::webview::NewWindowResponse::Deny
                })
                .build()?;
            let last_monitor = started.state.config().window.last_monitor.clone();
            if let Err(e) = place(
                &window,
                last_monitor.as_ref(),
                started.monitor.as_deref(),
                started.fullscreen,
                &profile,
                false,
            ) {
                tracing::warn!("cannot place the window: {e}");
            }
            // The window's own settings: a profile resizes the window right away, fullscreen
            // switches the frame off or on.
            started
                .state
                .window_fullscreen
                .store(started.fullscreen, Ordering::Relaxed);
            let hook_window = window.clone();
            let monitor = started.monitor.clone();
            let shown = Arc::new(Mutex::new(profile.clone()));
            let state = started.state.clone();
            let hook: mfd_server::WindowHook = Arc::new(move |command: WindowCommand| {
                let w = hook_window.clone();
                let monitor = monitor.clone();
                let shown = shown.clone();
                let fullscreen = state.window_fullscreen.load(Ordering::Relaxed);
                let result = hook_window.run_on_main_thread(move || {
                    let p = match command {
                        WindowCommand::Profile(p) => {
                            *shown.lock().unwrap_or_else(|e| e.into_inner()) = p.clone();
                            p
                        }
                        WindowCommand::Fullscreen(on) => {
                            let p = shown.lock().unwrap_or_else(|e| e.into_inner()).clone();
                            if let Err(e) = set_fullscreen(&w, on) {
                                tracing::warn!("cannot switch fullscreen: {e}");
                            }
                            if on {
                                return;
                            }
                            p
                        }
                    };
                    if let Err(e) = place(&w, None, monitor.as_deref(), fullscreen, &p, true) {
                        tracing::warn!("cannot place the window: {e}");
                    }
                    if let Err(e) = w.set_title(&format!("RustyMFD · {}", p.name)) {
                        tracing::warn!("cannot set the window title: {e}");
                    }
                });
                if let Err(e) = result {
                    tracing::warn!("cannot reach the window: {e}");
                }
            });
            let _ = started.state.window.set(hook);
            // Remember the monitor the window is closed on: it opens there next time.
            let state = started.state.clone();
            let closing = window.clone();
            window.on_window_event(move |event| {
                if let tauri::WindowEvent::CloseRequested { .. } = event
                    && let Ok(Some(m)) = closing.current_monitor()
                {
                    let seen = monitor_ref(&m);
                    if state.config().window.last_monitor.as_ref() != Some(&seen) {
                        tracing::info!(monitor = %seen.name, "window closed; remembering its monitor");
                        state.update_config(|c| c.window.last_monitor = Some(seen));
                    }
                }
            });
            window.show()?;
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
