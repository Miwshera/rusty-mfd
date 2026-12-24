//! The Tauri window. It loads the UI from the integrated web server, so the window and every
//! browser show the same thing, and places itself on the display the profile describes.

#[cfg(windows)]
use std::sync::atomic::AtomicU32;
#[cfg(any(windows, test))]
use std::sync::atomic::AtomicU64;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};
use std::time::Duration;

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
fn find_last(monitors: &[MonitorRef], last: &MonitorRef) -> Option<usize> {
    let size = |m: &MonitorRef| (m.width, m.height) == (last.width, last.height);
    monitors
        .iter()
        .position(|m| size(m) && m.name == last.name)
        .or_else(|| {
            monitors
                .iter()
                .position(|m| size(m) && (m.x, m.y) == (last.x, last.y))
        })
}

/// `--monitor`: an index or part of the name.
fn find_wanted(monitors: &[MonitorRef], wanted: &str) -> Option<usize> {
    if let Some(i) = wanted.parse().ok().filter(|i| *i < monitors.len()) {
        return Some(i);
    }
    let wanted = wanted.to_lowercase();
    monitors
        .iter()
        .position(|m| m.name.to_lowercase().contains(&wanted))
}

/// Where the window goes.
#[derive(Debug, PartialEq)]
enum Choice {
    /// The monitor (by index) that it belongs on.
    Right(usize),
    /// Only a substitute, if there is any: the monitor it belongs on may still turn up.
    Substitute(Option<usize>),
}

/// Picks the monitor: `--monitor` (index or part of the name), else one whose resolution matches
/// the profile (preferring a secondary display), else `current` (the window's monitor, when the
/// profile changes while it runs), else `last` (where the window was closed), else the primary one.
fn choose(
    monitors: &[MonitorRef],
    primary: Option<&MonitorRef>,
    current: Option<&MonitorRef>,
    last: Option<&MonitorRef>,
    wanted: Option<&str>,
    profile: &DisplayProfile,
) -> Choice {
    if let Some(wanted) = wanted {
        return find_wanted(monitors, wanted).map_or(Choice::Substitute(None), Choice::Right);
    }
    let same = |a: &MonitorRef, b: &MonitorRef| a.name == b.name && (a.x, a.y) == (b.x, b.y);
    let is_primary = |m: &MonitorRef| primary.is_some_and(|p| same(p, m));
    let size = (profile.width, profile.height);
    let found = monitors
        .iter()
        .enumerate()
        .filter(|(_, m)| (m.width, m.height) == size || (m.height, m.width) == size)
        .min_by_key(|(_, m)| is_primary(m))
        .map(|(i, _)| i)
        .or_else(|| current.and_then(|c| monitors.iter().position(|m| same(c, m))))
        .or_else(|| last.and_then(|l| find_last(monitors, l)));
    if let Some(i) = found {
        return Choice::Right(i);
    }
    Choice::Substitute(monitors.iter().position(is_primary))
}

/// Gives the window the profile's size on the monitor that fits it: at startup, and again
/// whenever the profile is changed in the window's settings (`running`). A running window stays
/// on its monitor and where it is, unless another monitor has exactly the profile's size. False if
/// the monitor it belongs on is not there.
fn place(
    window: &WebviewWindow,
    last_monitor: Option<&MonitorRef>,
    wanted_monitor: Option<&str>,
    fullscreen: bool,
    profile: &DisplayProfile,
    running: bool,
) -> anyhow::Result<bool> {
    let monitors = window.available_monitors()?;
    let known: Vec<MonitorRef> = monitors.iter().map(monitor_ref).collect();
    let primary = window.primary_monitor()?.as_ref().map(monitor_ref);
    let current = if running {
        window.current_monitor()?.as_ref().map(monitor_ref)
    } else {
        None
    };
    let choice = choose(
        &known,
        primary.as_ref(),
        current.as_ref(),
        last_monitor,
        wanted_monitor,
        profile,
    );
    let (right, chosen) = match choice {
        Choice::Right(i) => (true, Some(i)),
        Choice::Substitute(i) => (false, i),
    };
    let Some(monitor) = chosen.and_then(|i| monitors.get(i)) else {
        if let Some(wanted) = wanted_monitor {
            tracing::warn!(monitor = wanted, "monitor not found; see --list-monitors");
        }
        if window.is_maximized()? {
            window.unmaximize()?;
        }
        window.set_size(PhysicalSize::new(profile.width, profile.height))?;
        return Ok(right);
    };
    tracing::info!(
        "window on monitor {}",
        monitor.name().map_or("(unnamed)", String::as_str)
    );
    let stays = current.as_ref().is_some_and(|c| *c == monitor_ref(monitor));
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
    Ok(right)
}

/// Position and size of the window.
#[cfg(any(windows, test))]
type Rect = (i32, i32, u32, u32);

/// The monitor that the fullscreen window should cover but does not. Windows moves and resizes
/// windows when the displays change, for example at login, and not always to the pixel.
///
/// `home` is the monitor the window belongs on. After a change of the displays it goes back
/// there; otherwise it stays on `current`, where the user may have moved it. While its home is
/// `missing`, it is left alone.
#[cfg(any(windows, test))]
fn uncovered(
    monitors: &[MonitorRef],
    changed: bool,
    home: Option<usize>,
    missing: bool,
    current: Option<usize>,
    window: Rect,
) -> Option<usize> {
    if missing {
        return None;
    }
    let target = if changed { home.or(current) } else { current }?;
    let m = monitors.get(target)?;
    ((m.x, m.y, m.width, m.height) != window).then_some(target)
}

/// Turns a burst of notices into one action, once none has come for a while.
#[cfg(any(windows, test))]
#[derive(Default)]
struct Quiet {
    notices: AtomicU64,
    waiting: AtomicBool,
}

#[cfg(any(windows, test))]
impl Quiet {
    /// Takes a notice. True if the caller is to wait with [`Quiet::settled`]; else someone does.
    fn notice(&self) -> bool {
        self.notices.fetch_add(1, Ordering::SeqCst);
        !self.waiting.swap(true, Ordering::SeqCst)
    }

    async fn settled(&self, pause: Duration) {
        loop {
            let seen = self.notices.load(Ordering::SeqCst);
            tokio::time::sleep(pause).await;
            if self.notices.load(Ordering::SeqCst) != seen {
                continue;
            }
            self.waiting.store(false, Ordering::SeqCst);
            // A notice in between saw us still waiting: it counts on us.
            if self.notices.load(Ordering::SeqCst) == seen
                || self.waiting.swap(true, Ordering::SeqCst)
            {
                return;
            }
        }
    }
}

/// How long the window and the displays must be left alone before the window is checked: Windows
/// may still be arranging them.
#[cfg(windows)]
const FIT_PAUSE: Duration = Duration::from_secs(2);
/// Corrections in a row that may fail before we give up until the displays change again.
#[cfg(windows)]
const FIT_TRIES: u32 = 3;

/// How often and how many times to look for the window's monitor when it is missing at the start:
/// at login, a display can turn up later than RustyMFD.
const MONITOR_CHECK: Duration = Duration::from_secs(2);
const MONITOR_CHECKS: u32 = 90;

/// How often to look whether the taskbar has come in front of the window.
#[cfg(windows)]
const TASKBAR_CHECK: Duration = Duration::from_secs(2);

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
    /// On a substitute monitor, until the right one turns up.
    waiting: AtomicBool,
    /// Notices that the window or the displays changed.
    #[cfg(windows)]
    changes: Quiet,
    /// The displays when the window was last checked.
    #[cfg(windows)]
    displays: Mutex<Vec<MonitorRef>>,
    /// Corrections since the window last covered its monitor.
    #[cfg(windows)]
    fit_tries: AtomicU32,
    /// The page shows text fields: the window needs the keyboard.
    keyboard: AtomicBool,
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

    /// False if the monitor the window belongs on is not there.
    fn place(&self, last_monitor: Option<&MonitorRef>, running: bool) -> bool {
        let fullscreen = self.state.window_fullscreen.load(Ordering::Relaxed);
        place(
            &self.window,
            last_monitor,
            self.monitor.as_deref(),
            fullscreen,
            &self.shown(),
            running,
        )
        .unwrap_or_else(|e| {
            tracing::warn!("cannot place the window: {e}");
            true
        })
    }

    /// A window that fits any monitor and has no place of its own misses none.
    fn belongs(&self, last: Option<&MonitorRef>) -> bool {
        self.monitor.is_some() || last.is_some() || !self.shown().fill
    }

    /// The window or the displays changed: checks the fullscreen window once that is over.
    #[cfg_attr(not(windows), allow(clippy::unused_self))]
    fn check_fit(self: &Arc<Self>) {
        #[cfg(windows)]
        if self.state.window_fullscreen.load(Ordering::Relaxed) && self.changes.notice() {
            let me = self.clone();
            tauri::async_runtime::spawn(async move {
                me.changes.settled(FIT_PAUSE).await;
                let target = me.clone();
                let fit = move || {
                    if let Err(e) = target.fit() {
                        tracing::warn!("cannot check the window: {e}");
                    }
                };
                warn("reach the window", me.window.run_on_main_thread(fit));
            });
        }
    }

    /// Makes the fullscreen window cover its monitor again, if it does not.
    #[cfg(windows)]
    fn fit(&self) -> tauri::Result<()> {
        if !self.state.window_fullscreen.load(Ordering::Relaxed)
            || self.hidden.load(Ordering::Relaxed)
            || self.waiting.load(Ordering::Relaxed)
            || self.window.is_minimized()?
        {
            return Ok(());
        }
        let monitors = self.window.available_monitors()?;
        let known: Vec<MonitorRef> = monitors.iter().map(monitor_ref).collect();
        let changed = {
            let mut before = self.displays.lock().unwrap_or_else(PoisonError::into_inner);
            let changed = !before.is_empty() && *before != known;
            before.clone_from(&known);
            changed
        };
        if changed {
            self.fit_tries.store(0, Ordering::Relaxed);
        }
        let last = self.state.config().window.last_monitor.clone();
        let primary = self.window.primary_monitor()?.as_ref().map(monitor_ref);
        let home = match choose(
            &known,
            primary.as_ref(),
            None,
            last.as_ref(),
            self.monitor.as_deref(),
            &self.shown(),
        ) {
            Choice::Right(i) => Some(i),
            Choice::Substitute(_) => None,
        };
        let current = self.window.current_monitor()?.as_ref().map(monitor_ref);
        let current = current.and_then(|c| known.iter().position(|m| *m == c));
        let (pos, size) = (self.window.outer_position()?, self.window.outer_size()?);
        let missing = home.is_none() && self.belongs(last.as_ref());
        let rect = (pos.x, pos.y, size.width, size.height);
        let Some(i) = uncovered(&known, changed, home, missing, current, rect) else {
            self.fit_tries.store(0, Ordering::Relaxed);
            return Ok(());
        };
        let tries = self.fit_tries.fetch_add(1, Ordering::Relaxed);
        if tries >= FIT_TRIES {
            if tries == FIT_TRIES {
                tracing::warn!(?rect, "the window does not stay on its monitor; leaving it");
            }
            return Ok(());
        }
        let m = &known[i];
        let to = (m.x, m.y, m.width, m.height);
        tracing::info!(monitor = %m.name, from = ?rect, ?to, "fitting the window to its monitor");
        cover(&self.window, &monitors[i])?;
        self.above_taskbar();
        Ok(())
    }

    /// Looks for the missing monitor for a few minutes and then moves the window there.
    fn wait_for_monitor(self: &Arc<Self>, last: Option<MonitorRef>) {
        if self.waiting.swap(true, Ordering::Relaxed) {
            return;
        }
        tracing::info!("the window's monitor is not there yet; looking for it");
        let me = self.clone();
        tauri::async_runtime::spawn(async move {
            for _ in 0..MONITOR_CHECKS {
                tokio::time::sleep(MONITOR_CHECK).await;
                if !me.waiting.load(Ordering::Relaxed) {
                    return;
                }
                let (target, last) = (me.clone(), last.clone());
                let look = move || target.look_for_monitor(last.as_ref());
                warn("reach the window", me.window.run_on_main_thread(look));
            }
            me.waiting.store(false, Ordering::Relaxed);
        });
    }

    fn look_for_monitor(&self, last: Option<&MonitorRef>) {
        if !self.waiting.load(Ordering::Relaxed) {
            return;
        }
        let Ok(monitors) = self.window.available_monitors() else {
            return;
        };
        let known: Vec<MonitorRef> = monitors.iter().map(monitor_ref).collect();
        let choice = choose(
            &known,
            None,
            None,
            last,
            self.monitor.as_deref(),
            &self.shown(),
        );
        if matches!(choice, Choice::Right(_)) {
            self.place(last, false);
            self.waiting.store(false, Ordering::Relaxed);
        }
    }

    fn show(self: &Arc<Self>) {
        if !self.placed.swap(true, Ordering::Relaxed) {
            let fullscreen = self.state.window_fullscreen.load(Ordering::Relaxed);
            warn("change the frame", set_frame(&self.window, fullscreen));
            let last = self.state.config().window.last_monitor.clone();
            if !self.place(last.as_ref(), false) && self.belongs(last.as_ref()) {
                self.wait_for_monitor(last);
            }
        }
        self.set_on_top();
        self.set_focusable();
        warn("show the window", self.window.show());
        warn("restore the window", self.window.unminimize());
        warn("focus the window", self.window.set_focus());
        self.hidden.store(false, Ordering::Relaxed);
        self.update_tray();
        self.tell_page();
        self.above_taskbar();
        self.check_fit();
    }

    fn hide(self: &Arc<Self>) {
        if !self.ensure_tray() {
            tracing::warn!("no system tray: the window stays");
            return;
        }
        self.remember_monitor();
        self.hidden.store(true, Ordering::Relaxed);
        if self.waiting.swap(false, Ordering::Relaxed) {
            // Look for the monitor again when the window comes back.
            self.placed.store(false, Ordering::Relaxed);
        }
        self.update_tray();
        warn("hide the window", self.window.hide());
        self.tell_page();
        tracing::info!("window hidden in the tray");
    }

    fn set_on_top(&self) {
        let on = self.state.config().window.always_on_top;
        warn("keep the window on top", self.window.set_always_on_top(on));
    }

    /// Taps leave the game in the foreground: a fullscreen window on a display of its own, while
    /// it has nothing to type into.
    fn leaves_focus(&self) -> bool {
        self.state.window_fullscreen.load(Ordering::Relaxed)
            && !self.keyboard.load(Ordering::Relaxed)
            && !self.state.config().window.tap_takes_focus
    }

    fn set_focusable(&self) {
        let focusable = !self.leaves_focus();
        warn("change the focus", self.window.set_focusable(focusable));
    }

    /// The window got the focus although it is to leave it to the game: gives it back.
    #[cfg_attr(not(windows), allow(clippy::unused_self))]
    fn give_focus_back(&self) {
        #[cfg(windows)]
        if self.leaves_focus()
            && !self.hidden.load(Ordering::Relaxed)
            && let Ok(window) = self.window.hwnd()
        {
            crate::foreground::give_back(window.0);
        }
    }

    /// The window covers its monitor and is to stay in front, so the taskbar must not cover it.
    #[cfg(windows)]
    fn beats_taskbar(&self) -> bool {
        self.state.window_fullscreen.load(Ordering::Relaxed)
            && !self.hidden.load(Ordering::Relaxed)
            && self.state.config().window.always_on_top
    }

    /// Back in front of the taskbar, if it covers the window.
    #[cfg_attr(not(windows), allow(clippy::unused_self))]
    fn above_taskbar(&self) {
        #[cfg(windows)]
        if self.beats_taskbar()
            && let Ok(window) = self.window.hwnd()
        {
            crate::taskbar::raise_above_taskbar(window.0);
        }
    }

    /// Looks after the taskbar as long as the window exists: nothing tells us when it is raised.
    #[cfg(windows)]
    fn watch_taskbar(self: &Arc<Self>) {
        let me = Arc::downgrade(self);
        tauri::async_runtime::spawn(async move {
            loop {
                tokio::time::sleep(TASKBAR_CHECK).await;
                let Some(me) = me.upgrade() else { return };
                if me.beats_taskbar() {
                    let target = me.clone();
                    let look = move || target.above_taskbar();
                    warn("reach the window", me.window.run_on_main_thread(look));
                }
            }
        });
    }

    fn quit(&self) {
        if !self.hidden.load(Ordering::Relaxed) {
            self.remember_monitor();
        }
        self.window.app_handle().exit(0);
    }

    /// Remembers the monitor the window is on: it opens there next time.
    fn remember_monitor(&self) {
        // A substitute is not worth remembering.
        if self.waiting.load(Ordering::Relaxed) {
            return;
        }
        if let Ok(Some(m)) = self.window.current_monitor() {
            let seen = monitor_ref(&m);
            if self.state.config().window.last_monitor.as_ref() != Some(&seen) {
                tracing::info!(monitor = %seen.name, "remembering the window's monitor");
                self.state
                    .update_config(|c| c.window.last_monitor = Some(seen));
            }
        }
    }

    /// The window moved, perhaps to another monitor. Remembered at once: when the computer shuts
    /// down, nobody closes the window. If the remembered monitor is gone, the system moved the
    /// window, not the user, and it still belongs there.
    fn moved(&self) {
        if self.hidden.load(Ordering::Relaxed) || self.window.is_minimized().unwrap_or(true) {
            return;
        }
        let last = self.state.config().window.last_monitor.clone();
        let Ok(Some(current)) = self.window.current_monitor() else {
            return;
        };
        if last.as_ref() == Some(&monitor_ref(&current)) {
            return;
        }
        let gone = last.is_some_and(|last| {
            self.window.available_monitors().is_ok_and(|all| {
                let known: Vec<MonitorRef> = all.iter().map(monitor_ref).collect();
                find_last(&known, &last).is_none()
            })
        });
        if !gone {
            self.remember_monitor();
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
                self.waiting.store(false, Ordering::Relaxed);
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
                self.set_focusable();
                self.above_taskbar();
            }
            WindowCommand::TapFocus => self.set_focusable(),
            WindowCommand::Keyboard(wanted) => {
                self.keyboard.store(wanted, Ordering::Relaxed);
                self.set_focusable();
                self.give_focus_back();
            }
            WindowCommand::OnTop(_) => {
                self.set_on_top();
                self.above_taskbar();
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
                waiting: AtomicBool::new(false),
                #[cfg(windows)]
                changes: Quiet::default(),
                #[cfg(windows)]
                displays: Mutex::default(),
                #[cfg(windows)]
                fit_tries: AtomicU32::new(0),
                keyboard: AtomicBool::new(false),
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
                match event {
                    tauri::WindowEvent::CloseRequested { api, .. }
                        if !closing.close_requested() =>
                    {
                        api.prevent_close();
                    }
                    tauri::WindowEvent::Moved(_) => {
                        closing.moved();
                        closing.check_fit();
                    }
                    tauri::WindowEvent::Resized(_) => closing.check_fit(),
                    tauri::WindowEvent::Focused(focused) => {
                        if *focused {
                            closing.give_focus_back();
                        }
                        closing.above_taskbar();
                    }
                    _ => {}
                }
            });

            #[cfg(windows)]
            {
                me.watch_taskbar();
                crate::foreground::watch();
                let target = Arc::downgrade(&me);
                let changed = move || {
                    if let Some(me) = target.upgrade() {
                        me.check_fit();
                    }
                };
                if !crate::displays::watch(window.hwnd()?.0, changed) {
                    tracing::warn!("cannot watch for changed displays");
                }
            }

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
    set_frame(window, true)?;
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
        set_frame(window, false)
    }
}

/// Takes the frame away for fullscreen, or gives it back.
fn set_frame(window: &WebviewWindow, fullscreen: bool) -> tauri::Result<()> {
    window.set_decorations(!fullscreen)?;
    // Without a frame, Windows keeps invisible edges for the shadow and for resizing: the desktop
    // showed through a gap of 8 pixels, and a touch at the edge could resize the window.
    #[cfg(windows)]
    {
        window.set_shadow(!fullscreen)?;
        window.set_resizable(!fullscreen)?;
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn monitor(name: &str, x: i32, width: u32, height: u32) -> MonitorRef {
        MonitorRef {
            name: name.to_owned(),
            x,
            y: 0,
            width,
            height,
        }
    }

    #[test]
    fn a_missing_display_is_waited_for() {
        let main = monitor("DISPLAY1", 0, 2560, 1440);
        let edge = monitor("DISPLAY2", 2560, 2560, 720);
        let mut profile = DisplayProfile::default_custom();
        (profile.width, profile.height, profile.fill) = (2560, 720, false);
        let pick = |all: &[MonitorRef], last, wanted, p: &DisplayProfile| {
            choose(all, Some(&main), None, last, wanted, p)
        };
        let both = [main.clone(), edge.clone()];
        let only = std::slice::from_ref(&main);

        assert_eq!(pick(&both, None, None, &profile), Choice::Right(1));
        assert_eq!(
            pick(only, None, None, &profile),
            Choice::Substitute(Some(0))
        );
        // A fixed profile in a window on the main monitor, where it was: nothing is missing.
        assert_eq!(pick(only, Some(&main), None, &profile), Choice::Right(0));
        assert_eq!(
            pick(only, None, Some("display2"), &profile),
            Choice::Substitute(None)
        );
        assert_eq!(
            pick(&both, None, Some("display2"), &profile),
            Choice::Right(1)
        );
        assert_eq!(pick(&both, None, Some("0"), &profile), Choice::Right(0));

        // A window that fits any monitor waits only for the one it was on.
        (profile.width, profile.height, profile.fill) = (1920, 1080, true);
        assert_eq!(
            pick(only, Some(&edge), None, &profile),
            Choice::Substitute(Some(0))
        );
        assert_eq!(pick(&both, Some(&edge), None, &profile), Choice::Right(1));
    }

    #[test]
    fn covers_its_monitor_after_windows_moved_it() {
        // A real desk: the display below two monitors, on a second graphics card.
        let at = |name: &str, x, y, width, height| MonitorRef {
            name: name.to_owned(),
            x,
            y,
            width,
            height,
        };
        let edge = at("DISPLAY1", 505, 1440, 2560, 720);
        let both = [at("DISPLAY6", 0, 0, 3440, 1440), edge.clone()];
        let right = (505, 1440, 2560, 720);
        let too_large = (497, 1432, 2576, 736);

        let fit = |changed, home, current, window| {
            uncovered(&both, changed, home, home.is_none(), current, window)
        };
        assert_eq!(fit(false, Some(1), Some(1), right), None);
        assert_eq!(fit(false, Some(1), Some(1), too_large), Some(1));
        assert_eq!(fit(true, Some(1), Some(1), right), None);
        // The displays changed and the window is on the wrong one: back home.
        assert_eq!(fit(true, Some(1), Some(0), (0, 0, 2560, 720)), Some(1));
        // The user moved it to the other monitor: it stays there and covers that one.
        assert_eq!(fit(false, Some(1), Some(0), (0, 0, 2560, 720)), Some(0));
        assert_eq!(fit(false, Some(1), Some(0), (0, 0, 3440, 1440)), None);
        // Its display is off: hands off.
        assert_eq!(fit(true, None, Some(0), (0, 0, 2560, 720)), None);
        assert_eq!(fit(false, None, Some(0), (0, 0, 2560, 720)), None);

        // The display has a new name and place: the profile's size still finds it.
        let mut profile = DisplayProfile::default_custom();
        (profile.width, profile.height, profile.fill) = (2560, 720, false);
        let old = at("DISPLAY7", 0, 0, 2560, 720);
        assert_eq!(
            choose(&both, Some(&both[0]), None, Some(&old), None, &profile),
            Choice::Right(1)
        );
    }

    #[tokio::test]
    async fn many_notices_make_one_check() {
        let quiet = Quiet::default();
        assert!(quiet.notice());
        let pause = Duration::from_millis(200);
        let start = std::time::Instant::now();
        let more = async {
            for _ in 0..5 {
                tokio::time::sleep(Duration::from_millis(50)).await;
                assert!(!quiet.notice(), "someone waits already");
            }
        };
        tokio::join!(quiet.settled(pause), more);
        assert!(start.elapsed() >= Duration::from_millis(400));
        assert!(quiet.notice(), "the next change is checked again");
    }

    /// Needs a desktop and WebView2, so not for every machine: `cargo test -- --ignored`.
    /// The window stays hidden.
    #[cfg(windows)]
    #[test]
    #[ignore = "needs a desktop"]
    fn fullscreen_leaves_no_gap() {
        use tauri::WebviewUrl::External;
        // Always the same folder: WebView2 holds its files until the test program ends.
        let data = std::env::temp_dir().join("mfd-window-test");
        let app = tauri::Builder::default()
            .any_thread()
            .build(tauri::generate_context!())
            .unwrap();
        for framed in [true, false] {
            let window = WebviewWindowBuilder::new(
                &app,
                format!("test-{framed}"),
                External("about:blank".parse().unwrap()),
            )
            .data_directory(data.clone())
            .decorations(framed)
            .visible(false)
            .build()
            .unwrap();
            let check = |monitor: &Monitor| {
                let inner = window.inner_position().unwrap();
                assert_eq!(
                    (inner.x, inner.y),
                    (monitor.position().x, monitor.position().y)
                );
                assert_eq!(window.inner_size().unwrap(), *monitor.size());
                assert_eq!(window.outer_size().unwrap(), *monitor.size());
            };
            for monitor in window.available_monitors().unwrap() {
                cover(&window, &monitor).unwrap();
                check(&monitor);
                // Off and on again.
                set_fullscreen(&window, false).unwrap();
                assert!(window.is_resizable().unwrap() && window.is_decorated().unwrap());
                cover(&window, &monitor).unwrap();
                check(&monitor);
                // As Windows left it after the displays changed: 8 pixels over on every side.
                let (pos, size) = (monitor.position(), monitor.size());
                window
                    .set_position(PhysicalPosition::new(pos.x - 8, pos.y - 8))
                    .unwrap();
                window
                    .set_size(PhysicalSize::new(size.width + 16, size.height + 16))
                    .unwrap();
                assert_ne!(window.outer_size().unwrap(), *size);
                cover(&window, &monitor).unwrap();
                check(&monitor);
            }
            window.destroy().unwrap();
        }
    }
}
