//! The Tauri window. It loads the UI from the integrated web server, so the window and every
//! browser show the same thing, and places itself on the display the profile describes.

use anyhow::Context as _;
use mfd_core::profiles::DisplayProfile;
use tauri::{
    Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

use crate::Started;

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

/// Picks the monitor: `--monitor` (index or part of the name), else one whose resolution matches
/// the profile (preferring a secondary display), else the primary one.
fn choose<'a>(
    monitors: &'a [Monitor],
    primary: Option<&Monitor>,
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
    let is_primary =
        |m: &Monitor| primary.is_some_and(|p| p.name() == m.name() && p.position() == m.position());
    let fits = |m: &&Monitor| {
        let s = m.size();
        (s.width, s.height) == (profile.width, profile.height)
            || (s.width, s.height) == (profile.height, profile.width)
    };
    monitors
        .iter()
        .filter(fits)
        .min_by_key(|m| is_primary(m))
        .or_else(|| monitors.iter().find(|m| is_primary(m)))
}

fn place(
    window: &WebviewWindow,
    started: &Started,
    profile: &DisplayProfile,
) -> anyhow::Result<()> {
    let monitors = window.available_monitors()?;
    let primary = window.primary_monitor()?;
    let Some(monitor) = choose(
        &monitors,
        primary.as_ref(),
        started.monitor.as_deref(),
        profile,
    ) else {
        window.set_size(PhysicalSize::new(profile.width, profile.height))?;
        return Ok(());
    };
    tracing::info!(
        "window on monitor {}",
        monitor.name().map_or("(unnamed)", String::as_str)
    );
    let pos = monitor.position();
    window.set_position(PhysicalPosition::new(pos.x, pos.y))?;
    if started.fullscreen {
        window.set_fullscreen(true)?;
    } else if profile.fill {
        // An ordinary monitor: use it, but leave the taskbar visible.
        window.maximize()?;
    } else {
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
            if let Err(e) = place(&window, &started, &profile) {
                tracing::warn!("cannot place the window: {e}");
            }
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
