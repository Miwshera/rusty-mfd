//! Display profiles: the resolution, touch support and layout of an external display.
//!
//! The UI takes its size from the active profile; a `fill` profile takes the size of the window
//! instead, for ordinary monitors of any resolution. Built-in profiles ship in the binary,
//! user profiles are JSON files in `<config dir>/rusty-mfd/profiles/`, and `custom` is defined
//! in the config.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// The id of the profile that the user defines in the settings.
pub const CUSTOM_ID: &str = "custom";

/// How the screens arrange their panels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    /// Very wide strip, 3:1 and wider (1920×480, 2560×720).
    Bar,
    /// Landscape around 16:9.
    Wide,
    /// Landscape closer to 4:3 or 5:3 (800×480).
    Standard,
    /// Taller than wide.
    Portrait,
}

impl Layout {
    /// Picks a layout from the aspect ratio.
    #[must_use]
    pub fn from_size(width: u32, height: u32) -> Self {
        let ratio = f64::from(width.max(1)) / f64::from(height.max(1));
        if ratio < 0.95 {
            Self::Portrait
        } else if ratio >= 2.6 {
            Self::Bar
        } else if ratio >= 1.7 {
            Self::Wide
        } else {
            Self::Standard
        }
    }
}

/// How much information the screens pack into the space.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Density {
    Compact,
    Normal,
    Comfortable,
}

/// One external display.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisplayProfile {
    pub id: String,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub touch: bool,
    pub layout: Layout,
    pub density: Density,
    /// Fill the window instead of drawing a `width`×`height` canvas: for ordinary monitors and
    /// resizable windows. `width` and `height` are then only the initial window size, and the
    /// UI picks the layout from the window's shape. Optional in the JSON, default `false`.
    #[serde(default)]
    pub fill: bool,
}

/// Limits that keep a typo from opening a 100 000 px window.
pub const MIN_SIDE: u32 = 120;
pub const MAX_SIDE: u32 = 7680;

#[derive(Debug, thiserror::Error)]
pub enum ProfileError {
    #[error("profile id must be 1-64 characters of a-z, 0-9 and '-'")]
    BadId,
    #[error("profile size must be between {MIN_SIDE} and {MAX_SIDE} pixels per side")]
    BadSize,
    #[error("reading the profile failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("the profile is not valid JSON: {0}")]
    Json(#[from] serde_json::Error),
}

impl DisplayProfile {
    pub fn validate(&self) -> Result<(), ProfileError> {
        let id_ok = !self.id.is_empty()
            && self.id.len() <= 64
            && self
                .id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if !id_ok {
            return Err(ProfileError::BadId);
        }
        let side_ok = |s: u32| (MIN_SIDE..=MAX_SIDE).contains(&s);
        if !side_ok(self.width) || !side_ok(self.height) {
            return Err(ProfileError::BadSize);
        }
        Ok(())
    }

    /// The default `custom` profile, before the user changes it.
    #[must_use]
    pub fn default_custom() -> Self {
        Self {
            id: CUSTOM_ID.to_owned(),
            name: "Custom".to_owned(),
            width: 1280,
            height: 720,
            touch: false,
            layout: Layout::Wide,
            density: Density::Normal,
            fill: false,
        }
    }
}

/// The default profile: fills the window on any monitor.
pub const FIT_WINDOW_ID: &str = "fit-window";

const BUILT_IN: &[&str] = &[
    include_str!("../profiles/fit-window.json"),
    include_str!("../profiles/lian-li-us88v1.json"),
    include_str!("../profiles/corsair-xeneon-edge.json"),
    include_str!("../profiles/generic-1080p.json"),
    include_str!("../profiles/generic-800x480.json"),
    include_str!("../profiles/tablet-portrait.json"),
];

/// Where a profile comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    BuiltIn,
    User,
    Custom,
}

#[derive(Clone, Debug, Serialize)]
pub struct ProfileEntry {
    #[serde(flatten)]
    pub profile: DisplayProfile,
    pub origin: Origin,
}

/// All known profiles, by id. A user profile replaces a built-in one with the same id.
#[derive(Clone, Debug, Default)]
pub struct ProfileStore {
    entries: BTreeMap<String, ProfileEntry>,
}

impl ProfileStore {
    /// Loads the built-in profiles, the user profiles in `user_dir` (if given) and `custom`.
    /// A broken user profile is logged and skipped.
    #[must_use]
    pub fn load(user_dir: Option<&Path>, custom: DisplayProfile) -> Self {
        let mut store = Self::default();
        for json in BUILT_IN {
            let profile: DisplayProfile =
                serde_json::from_str(json).expect("built-in profiles are valid JSON");
            profile.validate().expect("built-in profiles are valid");
            store.insert(profile, Origin::BuiltIn);
        }
        if let Some(dir) = user_dir {
            store.load_dir(dir);
        }
        store.set_custom(custom);
        store
    }

    fn load_dir(&mut self, dir: &Path) {
        let Ok(read) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in read.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "json") {
                continue;
            }
            match load_file(&path) {
                Ok(profile) if profile.id == CUSTOM_ID => {
                    tracing::warn!(?path, "ignoring user profile with the reserved id `custom`");
                }
                Ok(profile) => self.insert(profile, Origin::User),
                Err(e) => tracing::warn!(?path, "skipping user profile: {e}"),
            }
        }
    }

    fn insert(&mut self, profile: DisplayProfile, origin: Origin) {
        self.entries
            .insert(profile.id.clone(), ProfileEntry { profile, origin });
    }

    /// Replaces the `custom` profile. Its id is always `custom`.
    pub fn set_custom(&mut self, mut custom: DisplayProfile) {
        custom.id = CUSTOM_ID.to_owned();
        self.insert(custom, Origin::Custom);
    }

    #[must_use]
    pub fn get(&self, id: &str) -> Option<&DisplayProfile> {
        self.entries.get(id).map(|e| &e.profile)
    }

    pub fn entries(&self) -> impl Iterator<Item = &ProfileEntry> {
        self.entries.values()
    }
}

pub fn load_file(path: &Path) -> Result<DisplayProfile, ProfileError> {
    let profile: DisplayProfile = serde_json::from_slice(&std::fs::read(path)?)?;
    profile.validate()?;
    Ok(profile)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_ins_load() {
        let store = ProfileStore::load(None, DisplayProfile::default_custom());
        let lian = store.get("lian-li-us88v1").unwrap();
        assert_eq!((lian.width, lian.height, lian.touch), (1920, 480, false));
        assert_eq!(lian.layout, Layout::Bar);
        assert!(store.get("corsair-xeneon-edge").unwrap().touch);
        assert!(store.get(CUSTOM_ID).is_some());
        assert!(store.get(FIT_WINDOW_ID).unwrap().fill);
        assert!(!lian.fill, "fill defaults to false");
    }

    #[test]
    fn example_schema_parses() {
        let json = r#"{"id":"lian-li-us88v1","name":"Lian Li 8.8\" Universal Screen","width":1920,
            "height":480,"touch":false,"layout":"bar","density":"compact"}"#;
        let p: DisplayProfile = serde_json::from_str(json).unwrap();
        assert_eq!(p.density, Density::Compact);
    }

    #[test]
    fn validation_rejects_bad_values() {
        let mut p = DisplayProfile::default_custom();
        p.width = 50_000;
        assert!(matches!(p.validate(), Err(ProfileError::BadSize)));
        p.width = 800;
        p.id = "Bad Id".into();
        assert!(matches!(p.validate(), Err(ProfileError::BadId)));
    }

    #[test]
    fn layout_follows_aspect_ratio() {
        assert_eq!(Layout::from_size(1920, 480), Layout::Bar);
        assert_eq!(Layout::from_size(2560, 720), Layout::Bar);
        assert_eq!(Layout::from_size(1920, 1080), Layout::Wide);
        assert_eq!(Layout::from_size(800, 480), Layout::Standard);
        assert_eq!(Layout::from_size(800, 1280), Layout::Portrait);
    }

    #[test]
    fn user_dir_overrides_and_skips_broken() {
        let dir = std::env::temp_dir().join(format!("mfd-prof-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("mine.json"),
            r#"{"id":"mine","name":"Mine","width":1024,"height":600,"touch":true,"layout":"standard","density":"normal"}"#,
        )
        .unwrap();
        std::fs::write(dir.join("broken.json"), "{").unwrap();
        let store = ProfileStore::load(Some(&dir), DisplayProfile::default_custom());
        assert_eq!(store.get("mine").unwrap().width, 1024);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
