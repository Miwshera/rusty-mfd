//! Where the RSI Launcher is, so that a button on the standby screen can start it.
//!
//! RustyMFD only starts the program, and only when somebody presses the button. It passes no
//! arguments and never touches the launcher, its login or the game's files.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LauncherConfig {
    /// The program to start. Empty: the usual place.
    pub path: String,
}

/// Where the launcher usually is: its own installer's folder on Windows, the start script of the
/// Linux Users Group's helper on Linux.
#[must_use]
pub fn default_path() -> Option<PathBuf> {
    if cfg!(windows) {
        let programs = std::env::var_os("ProgramW6432")
            .or_else(|| std::env::var_os("ProgramFiles"))
            .map_or_else(|| PathBuf::from(r"C:\Program Files"), PathBuf::from);
        Some(
            programs
                .join("Roberts Space Industries")
                .join("RSI Launcher")
                .join("RSI Launcher.exe"),
        )
    } else {
        dirs::home_dir().map(|h| h.join("Games/star-citizen/sc-launch.sh"))
    }
}

/// A path as people paste it: Windows' "Copy as path" puts it in quotes.
#[must_use]
pub fn clean_path(text: &str) -> String {
    let text = text.trim();
    text.strip_prefix('"')
        .and_then(|t| t.strip_suffix('"'))
        .unwrap_or(text)
        .trim()
        .to_owned()
}

/// Checks that `path` is a program this system can start.
///
/// # Errors
/// A message for the user.
pub fn check(path: &Path) -> Result<(), String> {
    if !path.is_absolute() {
        return Err("enter the full path of the launcher".to_owned());
    }
    if !path.is_file() {
        return Err(format!("there is no file {}", path.display()));
    }
    #[cfg(windows)]
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
    {
        return Err("the launcher must be an .exe file".to_owned());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(path).map_or(0, |m| m.permissions().mode());
        if mode & 0o111 == 0 {
            return Err(format!("{} is not executable", path.display()));
        }
    }
    Ok(())
}

impl LauncherConfig {
    /// The chosen path, else the usual one, whether or not the file exists.
    #[must_use]
    pub fn target(&self) -> Option<PathBuf> {
        if self.path.is_empty() {
            default_path()
        } else {
            Some(PathBuf::from(&self.path))
        }
    }

    /// The program to start.
    ///
    /// # Errors
    /// A message for the user when it is not there.
    pub fn locate(&self) -> Result<PathBuf, String> {
        let path = self.target().ok_or("no launcher found")?;
        check(&path)?;
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pasted_paths() {
        assert_eq!(clean_path(" \"C:\\a b\\x.exe\" "), "C:\\a b\\x.exe");
        assert_eq!(clean_path("/opt/x"), "/opt/x");
        assert_eq!(clean_path("\""), "\"");
    }

    #[test]
    fn only_programs_that_exist() {
        assert!(check(Path::new("launcher.exe")).is_err(), "relative");
        let dir = std::env::temp_dir().join(format!("mfd-launcher-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(check(&dir).is_err(), "a folder");
        let file = dir.join("start.exe");
        assert!(check(&file).is_err(), "missing");
        std::fs::write(&file, "").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert!(check(&file).is_err(), "not executable");
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let config = LauncherConfig {
            path: file.display().to_string(),
        };
        assert_eq!(config.locate().unwrap(), file);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
