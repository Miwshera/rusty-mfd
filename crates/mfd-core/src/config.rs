//! The config file: `<config dir>/rusty-mfd/config.toml`.
//!
//! It never holds the game passphrase: that lives in the OS keyring (see [`crate::secret`]).

use std::collections::BTreeMap;
use std::io::Write as _;
use std::net::IpAddr;
use std::path::{Path, PathBuf};

use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::profiles::DisplayProfile;

pub const DEFAULT_GAME_ADDR: &str = "127.0.0.1:2942";
pub const DEFAULT_HTTP_PORT: u16 = 2943;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Address of the game's telemetry service, `host:port`.
    pub game_addr: String,
    /// Id of the display profile the GUI window uses, and the default for web clients.
    pub profile: String,
    /// The user-defined `custom` profile.
    pub custom_profile: DisplayProfile,
    /// Units for speed and temperature.
    pub units: crate::units::Units,
    /// Whether to look for new versions of rusty-mfd.
    pub updates: crate::update::UpdateConfig,
    pub server: ServerConfig,
    pub window: WindowConfig,
    /// Game actions from touch controls.
    pub actions: ActionsConfig,
    pub emotes: EmotesConfig,
    /// The weather on the standby screen.
    pub weather: crate::weather::WeatherConfig,
    /// RSI's services on the standby screen.
    pub rsi_status: crate::rsi_status::RsiStatusConfig,
    /// The RSI Launcher that the standby screen can start.
    pub launcher: crate::launcher::LauncherConfig,
    /// Panel arrangements chosen by the user: profile id → screen → panel ids in slot order.
    /// A screen without an entry uses its designed order.
    pub layouts: BTreeMap<String, Layouts>,
}

/// The panel order of each screen of one display profile.
pub type Layouts = BTreeMap<String, Vec<String>>;

/// The screens whose panels can be arranged.
pub const ARRANGEABLE_SCREENS: [&str; 7] = [
    "pilot", "ground", "seat", "on_foot", "turret", "crew", "offline",
];

/// Checks a panel order sent by a client: a few short ids, no duplicates.
///
/// # Errors
/// A message for the user when the order is not acceptable.
pub fn validate_layout(screen: &str, ids: &[String]) -> Result<(), String> {
    if !ARRANGEABLE_SCREENS.contains(&screen) {
        return Err(format!(
            "panels of the screen `{screen}` cannot be arranged"
        ));
    }
    if ids.is_empty() || ids.len() > 24 {
        return Err("a layout has 1 to 24 panels".to_owned());
    }
    let valid = |id: &String| {
        (1..=32).contains(&id.len())
            && id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
    };
    if !ids.iter().all(valid) {
        return Err("panel ids are 1 to 32 characters a-z, 0-9, _ or -".to_owned());
    }
    let unique: std::collections::BTreeSet<_> = ids.iter().collect();
    if unique.len() != ids.len() {
        return Err("a panel appears twice".to_owned());
    }
    Ok(())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerConfig {
    /// Address the integrated web server listens on. `127.0.0.1` keeps it on this computer.
    pub bind: IpAddr,
    pub port: u16,
    /// Clients that are not on this computer must send this token.
    pub token: String,
    /// Upper limit of snapshots per second sent to each client.
    pub max_rate_hz: u32,
}

/// Game actions: off until the user switches them on, on the computer that runs RustyMFD.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ActionsConfig {
    pub enabled: bool,
}

/// The emotes the on-foot screens show first, on every device.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct EmotesConfig {
    /// Names without `emote_`. `None`: RustyMFD's own choice.
    pub favourites: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowConfig {
    /// Monitor index or name for the GUI window. `None` picks the monitor whose resolution matches
    /// the profile, else the primary one.
    pub monitor: Option<String>,
    /// Borderless fullscreen on the chosen monitor.
    pub fullscreen: bool,
    /// In front of all other windows; with `fullscreen` also in front of the taskbar.
    pub always_on_top: bool,
    /// Taps in the fullscreen window take the keyboard and mouse away from the game, as in any
    /// other window. Off: the game stays in the foreground.
    pub tap_takes_focus: bool,
    /// The monitor the window was on when it was last closed. It opens there again unless
    /// `monitor` or the profile's resolution picks another.
    pub last_monitor: Option<MonitorRef>,
    /// What closing the window does, where the system has a tray.
    pub on_close: OnClose,
    /// Start hidden in the system tray.
    pub start_minimized: bool,
}

/// What closing the app window does. Without a system tray it always quits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OnClose {
    /// Ask, and remember the answer.
    #[default]
    Ask,
    /// Keep running in the system tray.
    Tray,
    Quit,
}

/// A monitor as the window last saw it. Names can change between starts (Windows numbers its
/// displays), so a monitor is found again by name and size, else by position and size.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonitorRef {
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            game_addr: DEFAULT_GAME_ADDR.to_owned(),
            profile: crate::profiles::FIT_WINDOW_ID.to_owned(),
            custom_profile: DisplayProfile::default_custom(),
            units: crate::units::Units::default(),
            updates: crate::update::UpdateConfig::default(),
            server: ServerConfig::default(),
            window: WindowConfig::default(),
            actions: ActionsConfig::default(),
            emotes: EmotesConfig::default(),
            weather: crate::weather::WeatherConfig::default(),
            rsi_status: crate::rsi_status::RsiStatusConfig::default(),
            launcher: crate::launcher::LauncherConfig::default(),
            layouts: BTreeMap::new(),
        }
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bind: IpAddr::from([127, 0, 0, 1]),
            port: DEFAULT_HTTP_PORT,
            token: String::new(),
            max_rate_hz: 20,
        }
    }
}

/// A random URL-safe token, 128 bits.
#[must_use]
pub fn new_token() -> String {
    const ALPHABET: &[u8] = b"abcdefghijkmnopqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rng = rand::rng();
    (0..22)
        .map(|_| ALPHABET[rng.random_range(0..ALPHABET.len())] as char)
        .collect()
}

/// `<config dir>/rusty-mfd`, e.g. `%APPDATA%\rusty-mfd` or `~/.config/rusty-mfd`.
#[must_use]
pub fn config_dir() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("rusty-mfd"))
}

#[must_use]
pub fn user_profiles_dir() -> Option<PathBuf> {
    config_dir().map(|d| d.join("profiles"))
}

impl Config {
    /// Loads the config from `path`, or the defaults if it does not exist. Makes a token if the
    /// config has none and saves it, so that the token stays the same between starts.
    ///
    /// A damaged file does not keep RustyMFD from starting: what can be read of it counts, and a
    /// copy of it stays beside the config.
    pub fn load_or_init(path: &Path) -> anyhow::Result<Self> {
        let mut config: Config = match std::fs::read(path) {
            Ok(bytes) => {
                let text = String::from_utf8_lossy(&bytes);
                toml::from_str(&text).unwrap_or_else(|e| {
                    let copy = path.with_extension("toml.broken");
                    let kept = std::fs::copy(path, &copy).is_ok();
                    tracing::error!(
                        copy = %copy.display(),
                        kept,
                        "{} is damaged, using what can be read of it: {e}",
                        path.display()
                    );
                    Self::salvage(&text)
                })
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Config::default(),
            Err(e) => return Err(e.into()),
        };
        if config.server.token.is_empty() {
            config.server.token = new_token();
            if let Err(e) = config.save(path) {
                tracing::warn!("could not save the config to {}: {e}", path.display());
            }
        }
        if config.custom_profile.validate().is_err() {
            tracing::warn!("the custom profile in the config is invalid, using the default");
            config.custom_profile = DisplayProfile::default_custom();
        }
        Ok(config)
    }

    /// The entries and sections of a damaged config that are valid by themselves.
    fn salvage(text: &str) -> Self {
        let mut good = toml::Table::new();
        for (key, value) in text.parse::<toml::Table>().unwrap_or_default() {
            let alone = toml::Table::from_iter([(key.clone(), value.clone())]);
            if alone.try_into::<Self>().is_ok() {
                good.insert(key, value);
            }
        }
        good.try_into().unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let text = toml::to_string_pretty(self)?;
        // Write to the disk, then rename, so neither a crash nor a power cut leaves half a config.
        let tmp = path.with_extension("toml.tmp");
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&tmp, path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_token() {
        let dir = std::env::temp_dir().join(format!("mfd-cfg-{}", std::process::id()));
        let path = dir.join("config.toml");
        let first = Config::load_or_init(&path).unwrap();
        assert_eq!(first.server.token.len(), 22);
        let second = Config::load_or_init(&path).unwrap();
        assert_eq!(first.server.token, second.server.token, "token is kept");
        assert_eq!(second.game_addr, DEFAULT_GAME_ADDR);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_damaged_file_keeps_what_is_valid() {
        let dir = std::env::temp_dir().join(format!("mfd-cfg-broken-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        let text = "game_addr = \"10.0.0.2:2942\"\n[window]\non_close = \"later\"\n\
                    [server]\ntoken = \"abc\"\nport = 9000\n";
        std::fs::write(&path, text).unwrap();
        let c = Config::load_or_init(&path).unwrap();
        assert_eq!(c.game_addr, "10.0.0.2:2942");
        assert_eq!((c.server.port, c.server.token.as_str()), (9000, "abc"));
        assert_eq!(c.window.on_close, OnClose::Ask);
        let copy = std::fs::read_to_string(dir.join("config.toml.broken")).unwrap();
        assert_eq!(copy, text);

        // After a power cut a file can be all zeros.
        std::fs::write(&path, [0; 64]).unwrap();
        let first = Config::load_or_init(&path).unwrap();
        assert_eq!(first.server.token.len(), 22);
        let second = Config::load_or_init(&path).unwrap();
        assert_eq!(first.server.token, second.server.token, "whole again");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn partial_file_uses_defaults() {
        let c: Config =
            toml::from_str("game_addr = \"10.0.0.2:2942\"\n[server]\nport = 9000").unwrap();
        assert_eq!(c.game_addr, "10.0.0.2:2942");
        assert_eq!(c.server.port, 9000);
        assert_eq!(c.server.max_rate_hz, 20);
    }
}
