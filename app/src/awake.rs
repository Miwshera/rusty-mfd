//! Keeps the display on, and the computer from locking itself, while the page asks for it.
//!
//! Not with the page's own wake lock: WebKitGTK does not pass it on to the desktop.

#[cfg(target_os = "linux")]
use std::time::Duration;

/// Holds the display awake until it is dropped. Belongs on one thread: Windows ends the request
/// with the thread that made it.
pub struct Awake {
    /// The desktop ends the request when this connection closes.
    #[cfg(target_os = "linux")]
    bus: dbus::blocking::Connection,
    #[cfg(target_os = "linux")]
    cookie: u32,
}

#[cfg(target_os = "linux")]
impl Awake {
    pub fn hold() -> anyhow::Result<Self> {
        let bus = dbus::blocking::Connection::new_session()?;
        let (cookie,): (u32,) =
            screen_saver(&bus).method_call(SERVICE, "Inhibit", ("RustyMFD", "Showing the game"))?;
        Ok(Self { bus, cookie })
    }
}

#[cfg(target_os = "linux")]
impl Drop for Awake {
    fn drop(&mut self) {
        let done: Result<(), dbus::Error> =
            screen_saver(&self.bus).method_call(SERVICE, "UnInhibit", (self.cookie,));
        if let Err(e) = done {
            tracing::warn!("cannot let the display go dark again: {e}");
        }
    }
}

#[cfg(target_os = "linux")]
const SERVICE: &str = "org.freedesktop.ScreenSaver";

#[cfg(target_os = "linux")]
fn screen_saver(
    bus: &dbus::blocking::Connection,
) -> dbus::blocking::Proxy<'static, &dbus::blocking::Connection> {
    bus.with_proxy(
        SERVICE,
        "/org/freedesktop/ScreenSaver",
        Duration::from_secs(1),
    )
}

#[cfg(windows)]
use windows_sys::Win32::System::Power::{
    ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState,
};

#[cfg(windows)]
impl Awake {
    pub fn hold() -> anyhow::Result<Self> {
        // SAFETY: only flags.
        let before = unsafe {
            SetThreadExecutionState(ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED)
        };
        anyhow::ensure!(before != 0, "Windows refused");
        Ok(Self {})
    }
}

#[cfg(windows)]
impl Drop for Awake {
    fn drop(&mut self) {
        // SAFETY: only flags.
        unsafe { SetThreadExecutionState(ES_CONTINUOUS) };
    }
}
