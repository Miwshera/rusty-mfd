//! The console on Windows.
//!
//! The release program there is a window program: a shell does not wait for it, and Ctrl+C in the
//! shell does not reach it. So headless mode opens a console window of its own, which shows the
//! log and stops the program when it is closed. Elsewhere the terminal does all of this.

/// Prints to the terminal the program was started from. False if there is none (Windows, started
/// with a double click or at login): then nobody sees what is printed.
pub fn attach_to_parent() -> bool {
    #[cfg(windows)]
    // SAFETY: no pointers; fails harmlessly without a parent console.
    unsafe {
        use windows_sys::Win32::System::Console::{
            ATTACH_PARENT_PROCESS, AttachConsole, GetConsoleWindow,
        };
        AttachConsole(ATTACH_PARENT_PROCESS) != 0 || !GetConsoleWindow().is_null()
    }
    #[cfg(not(windows))]
    true
}

/// Shows why the program cannot start, where there is no terminal to print it to.
#[cfg_attr(not(windows), allow(unused_variables))]
pub fn show_error(message: &str) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
        let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain([0]).collect() };
        let (text, title) = (wide(message), wide("RustyMFD cannot start"));
        // SAFETY: both strings are NUL-terminated and outlive the call; no owner window.
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONERROR,
            )
        };
    }
}

/// Opens a console window for this program. False if it already has one (debug builds and builds
/// without the `gui` feature stay in their terminal) or is not running on Windows.
pub fn open_own() -> bool {
    #[cfg(windows)]
    return windows::open_own();
    #[cfg(not(windows))]
    false
}

#[cfg(windows)]
mod windows {
    use std::os::windows::io::IntoRawHandle;

    use windows_sys::Win32::Foundation::HANDLE;
    use windows_sys::Win32::Storage::FileSystem::{FILE_TYPE_DISK, FILE_TYPE_PIPE, GetFileType};
    use windows_sys::Win32::System::Console::{
        AllocConsole, ENABLE_EXTENDED_FLAGS, ENABLE_QUICK_EDIT_MODE,
        ENABLE_VIRTUAL_TERMINAL_PROCESSING, GetConsoleMode, GetStdHandle, STD_ERROR_HANDLE,
        STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, SetConsoleMode, SetConsoleTitleW, SetStdHandle,
    };

    /// Opens `CONIN$` or `CONOUT$`; the handle stays open as long as the program runs.
    fn console_file(name: &str) -> Option<HANDLE> {
        std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(name)
            .ok()
            .map(|f| f.into_raw_handle().cast())
    }

    fn change_mode(handle: HANDLE, change: impl FnOnce(u32) -> u32) {
        let mut mode = 0;
        // SAFETY: `handle` is an open console handle and `mode` outlives the call.
        unsafe {
            if GetConsoleMode(handle, &mut mode) != 0 {
                SetConsoleMode(handle, change(mode));
            }
        }
    }

    pub fn open_own() -> bool {
        let std_ids = [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE];
        // Input or output redirected to a file or a pipe (`2> log.txt`, `--passphrase-stdin`)
        // stays that way.
        // SAFETY: both calls take plain values and accept invalid handles.
        let redirected = std_ids.map(|id| unsafe {
            let handle = GetStdHandle(id);
            matches!(GetFileType(handle), FILE_TYPE_DISK | FILE_TYPE_PIPE).then_some(handle)
        });
        // SAFETY: no arguments; fails if the program already has a console.
        if unsafe { AllocConsole() } == 0 {
            return false;
        }
        let (input, output) = (console_file("CONIN$"), console_file("CONOUT$"));
        for (id, (kept, console)) in std_ids
            .into_iter()
            .zip(redirected.into_iter().zip([input, output, output]))
        {
            if let Some(handle) = kept.or(console) {
                // SAFETY: the handle is open and never closed by us.
                unsafe { SetStdHandle(id, handle) };
            }
        }
        if let Some(output) = output {
            change_mode(output, |m| m | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
        }
        if let Some(input) = input {
            // With quick edit, a click into the window halts all output, and with it the server.
            change_mode(input, |m| {
                (m & !ENABLE_QUICK_EDIT_MODE) | ENABLE_EXTENDED_FLAGS
            });
        }
        let title: Vec<u16> = "RustyMFD (headless)\0".encode_utf16().collect();
        // SAFETY: `title` is a NUL-terminated UTF-16 string.
        unsafe { SetConsoleTitleW(title.as_ptr()) };
        true
    }
}
