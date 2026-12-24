//! Leaves the game in the foreground when a control in the window is tapped (Windows).
//!
//! The window is marked as one that taps do not activate. The web view inside it is made of
//! windows of the browser's own processes, which may take the focus all the same. So we also
//! remember which program was in front before, and hand the foreground back to it.

use std::sync::atomic::{AtomicPtr, Ordering};

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EVENT_SYSTEM_FOREGROUND, GetForegroundWindow, GetWindowThreadProcessId, IsIconic,
    IsWindowVisible, SetForegroundWindow, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
};

/// The last window of another program that was in front.
static OTHER: AtomicPtr<core::ffi::c_void> = AtomicPtr::new(std::ptr::null_mut());

fn is_ours(window: HWND) -> bool {
    let mut process = 0;
    // SAFETY: `process` outlives the call, which leaves it alone for an invalid window.
    unsafe {
        GetWindowThreadProcessId(window, &mut process);
        process == GetCurrentProcessId()
    }
}

fn remember(window: HWND) {
    if !window.is_null() && !is_ours(window) {
        OTHER.store(window, Ordering::Relaxed);
    }
}

unsafe extern "system" fn changed(
    _: HWINEVENTHOOK,
    _: u32,
    window: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    remember(window);
}

/// Starts to watch which program is in front. Call it once, from the thread of the window: the
/// notices arrive in its message loop.
pub fn watch() {
    // SAFETY: no arguments.
    remember(unsafe { GetForegroundWindow() });
    // SAFETY: the callback is a function of this program and lives as long as it does.
    let hook = unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            std::ptr::null_mut(),
            Some(changed),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        )
    };
    if hook.is_null() {
        tracing::warn!("cannot watch which program is in front");
    }
}

/// Brings our window to the front for typing. Windows may refuse; then the next tap does it,
/// because the window takes the focus by then.
pub fn take(ours: HWND) {
    // SAFETY: plain values; fails harmlessly.
    unsafe {
        if GetForegroundWindow() != ours {
            SetForegroundWindow(ours);
        }
    }
}

/// Puts the program that was in front before back there, if `ours` is in front now. Not if it is
/// on the same monitor, where it would cover our window.
pub fn give_back(ours: HWND) {
    let other = OTHER.load(Ordering::Relaxed);
    // SAFETY: plain values; the calls fail harmlessly for windows that are gone.
    let given = unsafe {
        GetForegroundWindow() == ours
            && !other.is_null()
            && IsWindowVisible(other) != 0
            && IsIconic(other) == 0
            && MonitorFromWindow(other, MONITOR_DEFAULTTONEAREST)
                != MonitorFromWindow(ours, MONITOR_DEFAULTTONEAREST)
            && SetForegroundWindow(other) != 0
    };
    if given {
        tracing::debug!("the foreground went back to the other program");
    }
}
