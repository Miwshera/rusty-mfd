//! Readable names from the game's entity names.
//!
//! The game reports seats and weapons by entity name: a manufacturer code, the item's class in
//! CamelCase, sometimes a size, and an instance id, e.g. `KLWE_LaserRepeater_S5_989442424290`.
//! The names players know ("CF-557 Galdereen Repeater") are not in the API; this makes the
//! entity names readable without a table that would need care with every patch.

use serde::Serialize;

/// Manufacturer codes as they appear in entity names. Unknown codes stay as they are.
const MAKERS: &[(&str, &str)] = &[
    // Vehicles
    ("AEGS", "Aegis"),
    ("ANVL", "Anvil"),
    ("AOPO", "Aopoa"),
    ("ARGO", "Argo"),
    ("BANU", "Banu"),
    ("CNOU", "C.O."),
    ("CRUS", "Crusader"),
    ("DRAK", "Drake"),
    ("ESPR", "Esperia"),
    ("GAMA", "Gatac"),
    ("GRIN", "Greycat"),
    ("KRIG", "Kruger"),
    ("MISC", "MISC"),
    ("MRAI", "Mirai"),
    ("ORIG", "Origin"),
    ("RSI", "RSI"),
    ("TMBL", "Tumbril"),
    ("VNCL", "Vanduul"),
    ("XIAN", "Aopoa"),
    // Weapons
    ("AMRS", "Amon & Reese"),
    ("APAR", "Apocalypse Arms"),
    ("BEHR", "Behring"),
    ("GATS", "Gallenson"),
    ("HRST", "Hurston"),
    ("JOKR", "Joker"),
    ("KBAR", "Knightbridge"),
    ("KLWE", "Klaus & Werner"),
    ("MXOX", "MaxOx"),
    ("PRAR", "Preacher"),
    ("TALN", "Talon"),
];

/// The manufacturer for a code from an entity name.
#[must_use]
pub fn maker(code: &str) -> Option<&'static str> {
    MAKERS.iter().find(|(c, _)| *c == code).map(|m| m.1)
}

/// Whether a part of an entity name is the instance id.
pub(crate) fn is_instance_id(part: &str) -> bool {
    part.len() >= 6 && part.chars().all(|c| c.is_ascii_digit())
}

/// `LaserRepeater` → `Laser Repeater`. Runs of capitals stay together (`EMP` stays `EMP`).
fn split_camel(word: &str) -> String {
    let chars: Vec<char> = word.chars().collect();
    let mut out = String::with_capacity(word.len() + 4);
    for (i, &c) in chars.iter().enumerate() {
        if i > 0 && c.is_uppercase() {
            let prev = chars[i - 1];
            let next_lower = chars.get(i + 1).is_some_and(|n| n.is_lowercase());
            if prev.is_lowercase() || prev.is_ascii_digit() || (prev.is_uppercase() && next_lower) {
                out.push(' ');
            }
        }
        out.push(c);
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct WeaponName {
    /// E.g. "Klaus & Werner Laser Repeater".
    pub name: String,
    /// The size from `S5`, if the name has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u8>,
}

/// A weapon's entity name made readable. Names that do not follow the scheme (`CF-337 Panther
/// Repeater`) come back unchanged.
#[must_use]
pub fn weapon(entity: &str) -> WeaponName {
    let unchanged = || WeaponName {
        name: entity.to_owned(),
        size: None,
    };
    if entity.contains(' ') || !entity.contains('_') {
        return unchanged();
    }
    let parts: Vec<&str> = entity
        .split('_')
        .filter(|p| !p.is_empty() && !is_instance_id(p))
        .collect();
    let Some((&code, rest)) = parts.split_first() else {
        return unchanged();
    };
    let mut size = None;
    let mut words: Vec<String> = Vec::new();
    for part in rest {
        match part.strip_prefix('S').and_then(|n| n.parse::<u8>().ok()) {
            Some(s) if size.is_none() => size = Some(s),
            _ => words.push(split_camel(part)),
        }
    }
    let maker = maker(code).unwrap_or(code);
    let name = if words.is_empty() {
        maker.to_owned()
    } else {
        format!("{maker} {}", words.join(" "))
    };
    WeaponName { name, size }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weapons_from_a_real_session() {
        assert_eq!(
            weapon("KLWE_LaserRepeater_S5_989442424290"),
            WeaponName {
                name: "Klaus & Werner Laser Repeater".into(),
                size: Some(5)
            }
        );
        assert_eq!(
            weapon("GATS_BallisticGatling_S2_1012060008106").name,
            "Gallenson Ballistic Gatling"
        );
        assert_eq!(
            weapon("AMRS_LaserCannon_S2_989595157406").name,
            "Amon & Reese Laser Cannon"
        );
    }

    #[test]
    fn unknown_codes_and_display_names() {
        assert_eq!(
            weapon("XXXX_EMPDevice_S4_123456789").name,
            "XXXX EMP Device"
        );
        assert_eq!(
            weapon("CF-337 Panther Repeater"),
            WeaponName {
                name: "CF-337 Panther Repeater".into(),
                size: None
            }
        );
    }
}
