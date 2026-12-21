//! Readable names from the game's seat entity names.
//!
//! The game reports the seat as an entity name such as `ANVL_Ballista_SCItem_Seat_Driver_1012060008135`
//! or `RSI_Galaxy_Pilot_SeatDashboard_989442424314`. For some vehicles (seen with the Anvil
//! Ballista in Star Citizen 5.0) this is the only hint of the vehicle: the game sends no vehicle
//! frame for them at all.

use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SeatLabel {
    /// Manufacturer and model, e.g. "Anvil Ballista". Empty if the name does not tell.
    pub vehicle: String,
    /// The position, e.g. "Driver", "Co-Pilot", "Gunner". Empty if the name does not tell.
    pub position: String,
}

/// Words that start the seat part of the name.
const POSITIONS: &[(&str, &str)] = &[
    ("Pilot", "Pilot"),
    ("CoPilot", "Co-Pilot"),
    ("Copilot", "Co-Pilot"),
    ("Driver", "Driver"),
    ("Gunner", "Gunner"),
    ("Turret", "Turret"),
    ("Captain", "Captain"),
    ("Engineer", "Engineer"),
    ("Operator", "Operator"),
];

/// Parts of entity names that say nothing to the player.
fn is_noise(part: &str) -> bool {
    matches!(part, "SCItem" | "Seat" | "SeatDashboard" | "Dashboard")
        || crate::names::is_instance_id(part)
}

#[must_use]
pub fn parse(name: &str) -> Option<SeatLabel> {
    let parts: Vec<&str> = name.split('_').filter(|p| !p.is_empty()).collect();
    let (&first, rest) = parts.split_first()?;
    let maker = crate::names::maker(first)?;

    let start = rest
        .iter()
        .position(|p| is_noise(p) || POSITIONS.iter().any(|(w, _)| w == p))
        .unwrap_or(rest.len());
    let model = rest[..start].join(" ");
    let position = rest[start..]
        .iter()
        .filter(|p| !is_noise(p))
        .map(|p| {
            POSITIONS
                .iter()
                .find(|(w, _)| w == p)
                .map_or((*p).to_owned(), |(_, label)| (*label).to_owned())
        })
        .collect::<Vec<_>>()
        .join(" ");
    let vehicle = if model.is_empty() {
        maker.to_owned()
    } else {
        format!("{maker} {model}")
    };
    Some(SeatLabel { vehicle, position })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn label(name: &str) -> (String, String) {
        let l = parse(name).unwrap();
        (l.vehicle, l.position)
    }

    #[test]
    fn names_from_a_real_session() {
        assert_eq!(
            label("ANVL_Ballista_SCItem_Seat_Driver_1012060008135"),
            ("Anvil Ballista".into(), "Driver".into())
        );
        assert_eq!(
            label("ANVL_Ballista_SCItem_Seat_Gunner_1012060008098"),
            ("Anvil Ballista".into(), "Gunner".into())
        );
        assert_eq!(
            label("RSI_Galaxy_Pilot_SeatDashboard_989442424314"),
            ("RSI Galaxy".into(), "Pilot".into())
        );
        assert_eq!(
            label("RSI_Galaxy_CoPilot_SeatDashboard_989442424399"),
            ("RSI Galaxy".into(), "Co-Pilot".into())
        );
    }

    #[test]
    fn unknown_names_give_none() {
        assert_eq!(parse(""), None);
        assert_eq!(parse("Chair_Bar_01"), None);
    }
}
