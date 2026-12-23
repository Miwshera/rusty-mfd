//! The icon in the system tray, and whether the system has one.

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Wry};

/// What the user asks for with the icon or its menu.
#[derive(Clone, Copy)]
pub enum Request {
    Show,
    Quit,
}

pub struct Tray {
    icon: TrayIcon,
    show: MenuItem<Wry>,
    quit: MenuItem<Wry>,
}

impl Tray {
    pub fn new(
        app: &AppHandle,
        on_request: impl Fn(Request) + Clone + Send + Sync + 'static,
    ) -> tauri::Result<Self> {
        // English until the page sends the texts in its language.
        let show = MenuItem::with_id(app, "show", "Show RustyMFD", true, None::<&str>)?;
        let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
        let on_click = on_request.clone();
        let icon = TrayIconBuilder::with_id("main")
            .icon(tauri::include_image!("icons/32x32.png"))
            .tooltip("RustyMFD")
            .menu(&Menu::with_items(app, &[&show, &quit])?)
            .show_menu_on_left_click(false)
            .on_menu_event(move |_, event| match event.id().as_ref() {
                "show" => on_request(Request::Show),
                "quit" => on_request(Request::Quit),
                _ => {}
            })
            // Linux reports no clicks: there the menu opens.
            .on_tray_icon_event(move |_, event| {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = event
                {
                    on_click(Request::Show);
                }
            })
            .build(app)?;
        Ok(Self { icon, show, quit })
    }

    pub fn set_labels(&self, show: &str, quit: &str) -> tauri::Result<()> {
        self.show.set_text(show)?;
        self.quit.set_text(quit)
    }

    pub fn set_visible(&self, visible: bool) -> tauri::Result<()> {
        self.icon.set_visible(visible)
    }
}

/// Whether the desktop shows tray icons now. A window hidden without one could not be reached.
#[cfg(not(target_os = "linux"))]
pub fn available() -> bool {
    true
}

/// Whether the desktop shows tray icons now (GNOME does only with an extension), and the library
/// for them is there: creating an icon without it would end the program.
#[cfg(target_os = "linux")]
pub fn available() -> bool {
    has_library() && has_host().unwrap_or(false)
}

#[cfg(target_os = "linux")]
fn has_library() -> bool {
    // The names libappindicator-sys looks for.
    static FOUND: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
        [
            "libayatana-appindicator3.so.1",
            "libappindicator3.so.1",
            "libayatana-appindicator3.so",
            "libappindicator3.so",
        ]
        .iter()
        // SAFETY: a system library that the tray icon loads just the same.
        .any(|name| match unsafe { libloading::Library::new(name) } {
            Ok(library) => {
                // Stays loaded: GTK types it registers must not disappear.
                std::mem::forget(library);
                true
            }
            Err(_) => false,
        })
    });
    *FOUND
}

#[cfg(target_os = "linux")]
fn has_host() -> Result<bool, dbus::Error> {
    use dbus::blocking::stdintf::org_freedesktop_dbus::Properties;
    let bus = dbus::blocking::Connection::new_session()?;
    bus.with_proxy(
        "org.kde.StatusNotifierWatcher",
        "/StatusNotifierWatcher",
        std::time::Duration::from_millis(500),
    )
    .get(
        "org.kde.StatusNotifierWatcher",
        "IsStatusNotifierHostRegistered",
    )
}
