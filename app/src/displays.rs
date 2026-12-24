//! Notices when Windows changes the displays: resolution, arrangement, one more or one less.
//!
//! Windows tells every window about it, but Tauri does not pass that message on. So we listen
//! in on the messages of our own window.

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::{WM_DISPLAYCHANGE, WM_NCDESTROY};

type Callback = Box<dyn Fn()>;

/// Tells our listener from others on the same window.
const ID: usize = 0x004d_4644;

unsafe extern "system" fn listen(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    callback: usize,
) -> LRESULT {
    let callback = callback as *mut Callback;
    match message {
        // SAFETY: `watch` made the callback; it lives until the window's last message, below.
        WM_DISPLAYCHANGE => unsafe { (*callback)() },
        WM_NCDESTROY => {
            // SAFETY: the window's last message: nobody uses the callback after this.
            unsafe {
                RemoveWindowSubclass(window, Some(listen), ID);
                drop(Box::from_raw(callback));
            }
        }
        _ => {}
    }
    // SAFETY: the message as it came.
    unsafe { DefSubclassProc(window, message, wparam, lparam) }
}

/// Calls `changed` whenever the displays change, as long as the window exists. Only once per
/// window and from its thread; false if Windows refuses.
pub fn watch(window: HWND, changed: impl Fn() + 'static) -> bool {
    let callback: *mut Callback = Box::into_raw(Box::new(Box::new(changed)));
    // SAFETY: `listen` frees the callback when the window goes.
    let ok = unsafe { SetWindowSubclass(window, Some(listen), ID, callback as usize) } != 0;
    if !ok {
        // SAFETY: not handed over, so still ours.
        drop(unsafe { Box::from_raw(callback) });
    }
    ok
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, SendMessageW, WM_NULL, WS_POPUP,
    };

    use super::*;

    #[test]
    fn hears_of_changed_displays() {
        let class: Vec<u16> = "Static".encode_utf16().chain([0]).collect();
        let null = std::ptr::null_mut();
        // SAFETY: the class name is NUL-terminated and one of the system's own. Never shown.
        let window = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                std::ptr::null(),
                WS_POPUP,
                0,
                0,
                9,
                9,
                null,
                null,
                null,
                std::ptr::null(),
            )
        };
        assert!(!window.is_null());
        let heard = Rc::new(Cell::new(0));
        let count = heard.clone();
        assert!(watch(window, move || count.set(count.get() + 1)));
        // SAFETY: our own window, on this thread.
        unsafe {
            SendMessageW(window, WM_NULL, 0, 0);
            SendMessageW(window, WM_DISPLAYCHANGE, 32, 0);
            SendMessageW(window, WM_DISPLAYCHANGE, 32, 0);
        }
        assert_eq!(heard.get(), 2);
        // SAFETY: as above.
        unsafe { DestroyWindow(window) };
        assert_eq!(Rc::strong_count(&heard), 1, "the callback is freed");
    }
}
