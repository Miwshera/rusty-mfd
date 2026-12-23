//! Keeps the fullscreen window above the Windows taskbar.
//!
//! The taskbar is an "always on top" window too, and among those the one raised last wins: a
//! click on it puts it in front of ours again. Raising ours never takes the keyboard focus.

use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::Graphics::Gdi::IntersectRect;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GW_HWNDPREV, GetClassNameW, GetWindow, GetWindowRect, HWND_TOPMOST, IsIconic, IsWindowVisible,
    SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos,
};

/// The taskbars of the primary monitor and of the others.
const TASKBARS: [&str; 2] = ["Shell_TrayWnd", "Shell_SecondaryTrayWnd"];
/// Windows can change while the list is walked: never loop forever.
const MAX_WINDOWS: usize = 10_000;

fn class(window: HWND) -> String {
    let mut name = [0u16; 64];
    // SAFETY: the buffer and its length belong together; an invalid window gives 0.
    let len = unsafe { GetClassNameW(window, name.as_mut_ptr(), 64) };
    String::from_utf16_lossy(&name[..usize::try_from(len).unwrap_or(0)])
}

fn overlap(a: HWND, b: HWND) -> bool {
    let empty = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let (mut ra, mut rb, mut both) = (empty, empty, empty);
    // SAFETY: the rectangles outlive the calls, which fail for invalid windows.
    unsafe {
        GetWindowRect(a, &mut ra) != 0
            && GetWindowRect(b, &mut rb) != 0
            && IntersectRect(&mut both, &ra, &rb) != 0
    }
}

/// Is a visible window of one of these classes in front of `window` and over a part of it?
fn covered_by(window: HWND, classes: &[&str]) -> bool {
    let mut above = window;
    for _ in 0..MAX_WINDOWS {
        // SAFETY: plain values; a window that is gone ends the list.
        above = unsafe { GetWindow(above, GW_HWNDPREV) };
        if above.is_null() {
            return false;
        }
        // SAFETY: as above.
        let visible = unsafe { IsWindowVisible(above) } != 0;
        if visible && classes.contains(&class(above).as_str()) && overlap(window, above) {
            return true;
        }
    }
    false
}

fn raise_above(window: HWND, classes: &[&str]) -> bool {
    // SAFETY: plain values; fails harmlessly for a window that is gone.
    if unsafe { IsIconic(window) } != 0 || !covered_by(window, classes) {
        return false;
    }
    let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS;
    // SAFETY: as above.
    unsafe { SetWindowPos(window, HWND_TOPMOST, 0, 0, 0, 0, flags) != 0 }
}

/// Puts the window in front of a taskbar that covers it. Does nothing if none does, so menus and
/// notifications stay in front.
pub fn raise_above_taskbar(window: HWND) {
    if raise_above(window, &TASKBARS) {
        tracing::debug!("window raised above the taskbar");
    }
}

#[cfg(test)]
mod tests {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, GetForegroundWindow, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
    };

    use super::*;

    /// A small topmost window far outside every monitor.
    fn window(class: &str, x: i32) -> HWND {
        let class: Vec<u16> = class.encode_utf16().chain([0]).collect();
        // SAFETY: the class name is NUL-terminated and one of the system's own.
        let window = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                class.as_ptr(),
                std::ptr::null(),
                WS_POPUP | WS_VISIBLE,
                x,
                -30_000,
                50,
                50,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        };
        assert!(!window.is_null());
        window
    }

    #[test]
    fn comes_in_front_only_of_what_covers_it() {
        // SAFETY: no arguments.
        let focus = unsafe { GetForegroundWindow() };
        let ours = window("Static", -30_000);
        let bar = window("Edit", -30_000);
        let elsewhere = window("ListBox", -29_000);

        assert!(covered_by(ours, &["Edit"]));
        assert!(!covered_by(ours, &["ListBox"]), "on another monitor");
        assert!(!raise_above(ours, &["ListBox"]));
        assert!(raise_above(ours, &["Edit"]));
        assert!(!covered_by(ours, &["Edit"]));
        assert!(covered_by(bar, &["Static"]));
        assert!(!raise_above(ours, &["Edit"]), "already in front");
        for w in [ours, bar, elsewhere] {
            assert_ne!(focus, w);
            // SAFETY: created above by this thread.
            unsafe { DestroyWindow(w) };
        }
    }
}
