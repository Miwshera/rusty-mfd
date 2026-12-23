//! Starts RustyMFD when the user logs in, if they switch that on.
//!
//! Windows: a value under the user's `Run` key, which the Task Manager lists under startup apps.
//! It is named like the product, because the uninstaller removes the value of that name (and
//! keeps it on updates). Linux: a desktop entry in `~/.config/autostart`.

use std::path::{Path, PathBuf};

pub struct Autostart {
    /// The program to start, with the config file if this run uses another than the usual one.
    program: PathBuf,
    config: Option<PathBuf>,
    place: system::Place,
}

impl Autostart {
    /// `None` if this system has no place for it.
    pub fn new(config: Option<&Path>) -> Option<Self> {
        // An AppImage runs from a temporary folder; the file the user has is in $APPIMAGE.
        let program = std::env::var_os("APPIMAGE")
            .filter(|_| cfg!(target_os = "linux"))
            .map(PathBuf::from)
            .or_else(|| std::env::current_exe().ok())?;
        Some(Self {
            program,
            config: config.and_then(|c| std::path::absolute(c).ok()),
            place: system::Place::usual()?,
        })
    }

    /// Points the entry to this copy if the one it names is gone (a portable folder was moved).
    /// An entry for another copy that still exists stays.
    pub fn repair(&self) {
        let Some(program) = self.place.program() else {
            return;
        };
        if program.exists() || program == self.program {
            return;
        }
        match self.place.write(&self.program, self.config.as_deref()) {
            Ok(()) => tracing::info!("autostart now points to this copy"),
            Err(e) => tracing::warn!("cannot correct the autostart entry: {e}"),
        }
    }
}

impl mfd_server::Autostart for Autostart {
    fn enabled(&self) -> bool {
        self.place.enabled()
    }

    fn set(&self, on: bool) -> Result<(), String> {
        if on {
            self.place.write(&self.program, self.config.as_deref())?;
            self.place.allow()
        } else {
            self.place.remove()
        }
    }
}

#[cfg(windows)]
mod system {
    use std::path::{Path, PathBuf};

    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_BINARY, RRF_RT_REG_SZ, RegDeleteKeyValueW,
        RegGetValueW, RegSetKeyValueW,
    };

    const NAME: &str = "RustyMFD";
    /// Windows ignores longer commands under `Run`.
    const MAX_COMMAND: usize = 260;

    /// The registry keys (tests use others).
    pub struct Place {
        pub run: String,
        /// Where the Task Manager notes what the user switched off there.
        pub approved: String,
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain([0]).collect()
    }

    fn check(code: u32) -> Result<(), String> {
        match code {
            ERROR_SUCCESS => Ok(()),
            _ => Err(std::io::Error::from_raw_os_error(code.cast_signed()).to_string()),
        }
    }

    fn read(key: &str, kind: u32) -> Option<Vec<u8>> {
        let mut data = vec![0u8; 2048];
        let mut size = u32::try_from(data.len()).ok()?;
        // SAFETY: the names are NUL-terminated, and `size` is the size of `data` in bytes.
        let code = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                wide(key).as_ptr(),
                wide(NAME).as_ptr(),
                kind,
                std::ptr::null_mut(),
                data.as_mut_ptr().cast(),
                &mut size,
            )
        };
        if code != ERROR_SUCCESS {
            return None;
        }
        data.truncate(size as usize);
        Some(data)
    }

    fn delete(key: &str) -> Result<(), String> {
        // SAFETY: both names are NUL-terminated.
        let code = unsafe {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(NAME).as_ptr())
        };
        if code == ERROR_FILE_NOT_FOUND {
            return Ok(());
        }
        check(code)
    }

    impl Place {
        #[allow(clippy::unnecessary_wraps)]
        pub fn usual() -> Option<Self> {
            let base = r"Software\Microsoft\Windows\CurrentVersion";
            Some(Self {
                run: format!(r"{base}\Run"),
                approved: format!(r"{base}\Explorer\StartupApproved\Run"),
            })
        }

        fn command(&self) -> Option<String> {
            let units: Vec<u16> = read(&self.run, RRF_RT_REG_SZ)?
                .as_chunks()
                .0
                .iter()
                .map(|unit| u16::from_le_bytes(*unit))
                .take_while(|u| *u != 0)
                .collect();
            String::from_utf16(&units).ok()
        }

        pub fn enabled(&self) -> bool {
            // An odd first byte: switched off in the Task Manager.
            self.command().is_some()
                && read(&self.approved, RRF_RT_REG_BINARY)
                    .and_then(|d| d.first().copied())
                    .is_none_or(|b| b % 2 == 0)
        }

        pub fn program(&self) -> Option<PathBuf> {
            let command = self.command()?;
            let (program, _) = command.strip_prefix('"')?.split_once('"')?;
            Some(PathBuf::from(program))
        }

        pub fn write(&self, program: &Path, config: Option<&Path>) -> Result<(), String> {
            let mut command = format!("\"{}\"", program.display());
            if let Some(config) = config {
                command.push_str(&format!(" --config \"{}\"", config.display()));
            }
            let data = wide(&command);
            if data.len() > MAX_COMMAND {
                return Err("the path of RustyMFD is too long for Windows' autostart".to_owned());
            }
            let size = u32::try_from(data.len() * 2).map_err(|e| e.to_string())?;
            // SAFETY: the names are NUL-terminated, and `size` is the size of `data` in bytes.
            check(unsafe {
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    wide(&self.run).as_ptr(),
                    wide(NAME).as_ptr(),
                    REG_SZ,
                    data.as_ptr().cast(),
                    size,
                )
            })
        }

        /// Takes back a "disabled" from the Task Manager.
        pub fn allow(&self) -> Result<(), String> {
            delete(&self.approved)
        }

        pub fn remove(&self) -> Result<(), String> {
            delete(&self.run)?;
            delete(&self.approved)
        }
    }

    #[cfg(test)]
    impl Place {
        pub fn for_test() -> Self {
            let base = format!(r"Software\RustyMFD-test-{}", std::process::id());
            Self {
                run: format!(r"{base}\Run"),
                approved: format!(r"{base}\Approved"),
            }
        }

        pub fn switch_off_elsewhere(&self) {
            let data = [3u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
            // SAFETY: the names are NUL-terminated, and the size is that of `data`.
            check(unsafe {
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    wide(&self.approved).as_ptr(),
                    wide(NAME).as_ptr(),
                    windows_sys::Win32::System::Registry::REG_BINARY,
                    data.as_ptr().cast(),
                    12,
                )
            })
            .unwrap();
        }

        pub fn clean_up(&self) {
            let base = self.run.trim_end_matches(r"\Run");
            // SAFETY: the name is NUL-terminated; it is the key `for_test` made up.
            unsafe {
                windows_sys::Win32::System::Registry::RegDeleteTreeW(
                    HKEY_CURRENT_USER,
                    wide(base).as_ptr(),
                );
            }
        }
    }
}

#[cfg(not(windows))]
mod system {
    use std::path::{Path, PathBuf};

    /// The desktop entry.
    pub struct Place(pub PathBuf);

    /// A value of type string: backslashes doubled.
    fn string(text: &str) -> String {
        text.replace('\\', r"\\")
    }

    /// A quoted argument of `Exec`, which is escaped as an argument and then as a string.
    fn argument(text: &str) -> String {
        let mut quoted = String::from("\"");
        for c in text.chars() {
            match c {
                '"' | '`' | '$' | '\\' => quoted.extend(['\\', c]),
                '%' => quoted.push_str("%%"),
                _ => quoted.push(c),
            }
        }
        quoted.push('"');
        string(&quoted)
    }

    fn text(path: &Path) -> Result<&str, String> {
        path.to_str()
            .filter(|t| !t.chars().any(char::is_control))
            .ok_or_else(|| format!("autostart cannot use the path {}", path.display()))
    }

    impl Place {
        pub fn usual() -> Option<Self> {
            dirs::config_dir().map(|d| Self(d.join("autostart/rusty-mfd.desktop")))
        }

        pub fn enabled(&self) -> bool {
            // Desktops switch an entry off with one of these lines.
            std::fs::read_to_string(&self.0).is_ok_and(|entry| {
                !entry.lines().any(|l| {
                    matches!(
                        l.replace(' ', "").as_str(),
                        "Hidden=true" | "X-GNOME-Autostart-enabled=false"
                    )
                })
            })
        }

        pub fn program(&self) -> Option<PathBuf> {
            let entry = std::fs::read_to_string(&self.0).ok()?;
            let program = entry.lines().find_map(|l| l.strip_prefix("TryExec="))?;
            Some(PathBuf::from(program.replace(r"\\", r"\")))
        }

        pub fn write(&self, program: &Path, config: Option<&Path>) -> Result<(), String> {
            let program = text(program)?;
            let mut exec = argument(program);
            if let Some(config) = config {
                exec.push_str(" --config ");
                exec.push_str(&argument(text(config)?));
            }
            let entry = format!(
                "[Desktop Entry]\nType=Application\nName=RustyMFD\n\
                 Comment=Star Citizen telemetry on external displays (unofficial)\n\
                 TryExec={}\nExec={exec}\nTerminal=false\n",
                string(program)
            );
            if let Some(dir) = self.0.parent() {
                std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            }
            std::fs::write(&self.0, entry).map_err(|e| e.to_string())
        }

        /// Nothing to take back: `write` made a new entry.
        #[allow(clippy::unnecessary_wraps, clippy::unused_self)]
        pub fn allow(&self) -> Result<(), String> {
            Ok(())
        }

        pub fn remove(&self) -> Result<(), String> {
            match std::fs::remove_file(&self.0) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
                _ => Ok(()),
            }
        }
    }

    #[cfg(test)]
    impl Place {
        pub fn for_test() -> Self {
            let dir = std::env::temp_dir().join(format!("mfd-autostart-{}", std::process::id()));
            Self(dir.join("rusty-mfd.desktop"))
        }

        pub fn switch_off_elsewhere(&self) {
            let entry = std::fs::read_to_string(&self.0).unwrap();
            std::fs::write(&self.0, entry + "Hidden=true\n").unwrap();
        }

        pub fn clean_up(&self) {
            let _ = std::fs::remove_dir_all(self.0.parent().unwrap());
        }
    }

    #[cfg(test)]
    #[test]
    fn awkward_paths() {
        assert_eq!(argument("/a b/$x"), r#""/a b/\\$x""#);
        assert_eq!(argument("/100%"), r#""/100%%""#);
        assert_eq!(argument(r"/a\b"), r#""/a\\\\b""#);
        assert!(text(Path::new("/a\nExec=evil")).is_err());
    }
}

#[cfg(test)]
mod tests {
    use mfd_server::Autostart as _;

    use super::*;

    #[test]
    fn on_off_and_repair() {
        // Written to a place of its own, never to the user's autostart.
        let exe = std::env::current_exe().unwrap();
        let auto = Autostart {
            program: exe.clone(),
            config: Some(std::env::temp_dir().join("my config.toml")),
            place: system::Place::for_test(),
        };
        assert!(!auto.enabled());
        auto.repair();
        assert!(!auto.enabled(), "a repair never switches it on");
        auto.set(false).unwrap();

        auto.set(true).unwrap();
        assert!(auto.enabled());
        assert_eq!(auto.place.program(), Some(exe.clone()));

        auto.place.switch_off_elsewhere();
        assert!(!auto.enabled(), "switched off in the system");
        auto.set(true).unwrap();
        assert!(auto.enabled());

        // Another copy: kept while it exists, else replaced.
        let other = std::env::temp_dir().join(format!("mfd other {}", std::process::id()));
        std::fs::write(&other, "").unwrap();
        auto.place.write(&other, None).unwrap();
        auto.repair();
        assert_eq!(auto.place.program(), Some(other.clone()));
        std::fs::remove_file(&other).unwrap();
        auto.repair();
        assert_eq!(auto.place.program(), Some(exe));

        auto.set(false).unwrap();
        assert!(!auto.enabled());
        auto.place.clean_up();
    }
}
