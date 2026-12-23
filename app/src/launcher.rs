//! Starts the RSI Launcher when somebody presses the button. See `mfd_core::launcher`.

use std::path::Path;

/// Through the shell, as a double click does, so Windows can ask for permission if needed.
#[cfg(windows)]
pub fn start(path: &Path) -> Result<(), String> {
    open::that_detached(path).map_err(|e| e.to_string())
}

/// As a process of its own, which outlives RustyMFD.
#[cfg(unix)]
pub fn start(path: &Path) -> Result<(), String> {
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};

    let mut command = Command::new(path);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);
    if let Some(dir) = path.parent() {
        command.current_dir(dir);
    }
    // An AppImage points programs at the libraries it brings along; Wine must not get those.
    if let Ok(appdir) = std::env::var("APPDIR")
        && !appdir.is_empty()
    {
        for (key, value) in std::env::vars_os() {
            if let Some(value) = value.to_str()
                && let Some(clean) = without_appdir(value, &appdir)
            {
                if clean.is_empty() {
                    command.env_remove(&key);
                } else {
                    command.env(&key, clean);
                }
            }
        }
        for key in ["APPDIR", "APPIMAGE", "ARGV0", "OWD"] {
            command.env_remove(key);
        }
    }
    let mut child = command.spawn().map_err(|e| e.to_string())?;
    // Collects the exit status, so no zombie stays behind.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// `value` (a list like `PATH`) without the entries inside the AppImage; `None` if it has none.
#[cfg(unix)]
fn without_appdir(value: &str, appdir: &str) -> Option<String> {
    let inside = |entry: &&str| Path::new(entry).starts_with(appdir);
    value.split(':').any(|e| inside(&e)).then(|| {
        value
            .split(':')
            .filter(|e| !e.is_empty() && !inside(e))
            .collect::<Vec<_>>()
            .join(":")
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn the_appimage_stays_out_of_the_environment() {
        let app = "/tmp/.mount_x";
        assert_eq!(
            without_appdir("/tmp/.mount_x/usr/bin:/usr/bin", app).as_deref(),
            Some("/usr/bin")
        );
        assert_eq!(
            without_appdir("/tmp/.mount_x/usr/lib:", app).as_deref(),
            Some("")
        );
        assert_eq!(without_appdir("/usr/bin:/bin", app), None);
    }

    #[test]
    fn starts_a_program() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("mfd-start-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let script = dir.join("start me.sh");
        std::fs::write(&script, "#!/bin/sh\necho \"$#\" > started\n").unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        start(&script).unwrap();
        let started = (0..100).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(20));
            std::fs::read_to_string(dir.join("started")).is_ok_and(|s| s == "0\n")
        });
        assert!(started, "runs in its own folder, without arguments");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
