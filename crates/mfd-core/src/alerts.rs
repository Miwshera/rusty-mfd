//! Alerts worth interrupting the player for, derived from several frames.
//!
//! The game does not report whether the character wears a helmet. What it does report is whether
//! the surrounding air is breathable and the blood oxygen saturation. So:
//! - `unbreathable`: the air outside the suit cannot be breathed. Harmless with a helmet, so a
//!   warning: "is your helmet on?".
//! - `oxygen_low`: the oxygen gauge is low while the air is not breathable: critical.
//! - `thin_air`: the game calls the air breathable, but the pressure is so low that a character
//!   without a helmet loses health (Yela, 0.11 atm). Also a warning: "is your helmet on?".
//!
//! The proto calls the gauge "blood oxygen", but in Star Citizen 5.0 it does not behave like one:
//! it jumps from 1.0 to a lower value at once and stays there, also in breathable air (seen
//! with 0.55..0.65 for minutes on a planet), and back to 1.0 when the helmet comes off. It looks
//! more like the suit supply. A low value alone is therefore no emergency; only together with
//! unbreathable air. (On Yela without a helmet it read 55% too, with health falling: the gauge
//! cannot tell the two apart, the pressure can at least say the air is thin.)
//!
//! Each condition must hold for a moment before it alerts, so a single odd frame (the game
//! sometimes sends one with oxygen 0) does not sound an alarm.

use std::collections::{BTreeMap, HashMap};
use std::time::{Duration, Instant};

use sc_telemetry_proto::v1::TelemetryStreamResponse;
use serde::Serialize;

use crate::context::Context;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertLevel {
    Warning,
    Critical,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Alert {
    /// Stable id, for example to remember that the user muted it.
    pub id: &'static str,
    pub level: AlertLevel,
    /// English texts. UIs with translations look the alert up by `id` and fill in `params`.
    pub title: String,
    pub detail: String,
    /// Numbers in the texts, e.g. `pct` for the oxygen level.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<&'static str, f64>,
}

/// Blood oxygen below this ratio counts as falling.
const OXYGEN_LOW: f32 = 0.95;
const UNBREATHABLE_HOLD: Duration = Duration::from_millis(500);
const OXYGEN_HOLD: Duration = Duration::from_millis(1000);
/// Below this pressure (atm) the game may still call the air breathable, but without a helmet the
/// character loses health (Yela, 0.11 atm). Inhabited planets measure 0.8..1.0 atm.
const THIN_AIR_ATM: f32 = 0.5;
const THIN_AIR_HOLD: Duration = Duration::from_millis(1000);

#[derive(Debug, Default)]
pub struct AlertTracker {
    since: HashMap<&'static str, Instant>,
}

impl AlertTracker {
    /// The alerts that apply now. Call once per frame.
    pub fn update(
        &mut self,
        frame: Option<&TelemetryStreamResponse>,
        context: Context,
        now: Instant,
    ) -> Vec<Alert> {
        let character = matches!(
            context,
            Context::OnFoot
                | Context::Eva
                | Context::Pilot { .. }
                | Context::Turret
                | Context::Crew
                | Context::Seated
        );
        let actor = frame.and_then(|f| f.actor.as_ref()).filter(|_| character);
        let unbreathable = actor
            .and_then(|a| a.environment.as_ref())
            .is_some_and(|e| !e.breathable_atmosphere);
        // In atm; 0 is open space, which the game reports as not breathable anyway.
        let pressure = actor
            .and_then(|a| a.vitals.as_ref())
            .map(|v| v.pressure)
            .filter(|p| *p > 0.0);
        let oxygen = actor
            .and_then(|a| a.vitals.as_ref())
            .and_then(|v| v.oxygen.as_ref())
            .map(|g| {
                if g.max > 0.0 {
                    g.current / g.max
                } else {
                    g.current
                }
            });

        let mut alerts = Vec::new();
        if self.held(
            "oxygen_low",
            unbreathable && oxygen.is_some_and(|o| o < OXYGEN_LOW),
            OXYGEN_HOLD,
            now,
        ) {
            let pct = (oxygen.unwrap_or(0.0) * 100.0).round();
            alerts.push(Alert {
                id: "oxygen_low",
                level: AlertLevel::Critical,
                title: format!("Oxygen {pct}%"),
                detail: "Air not breathable. Check helmet and suit supply!".to_owned(),
                params: BTreeMap::from([("pct", f64::from(pct))]),
            });
        }
        if self.held(
            "thin_air",
            !unbreathable && pressure.is_some_and(|p| p < THIN_AIR_ATM),
            THIN_AIR_HOLD,
            now,
        ) {
            alerts.push(Alert {
                id: "thin_air",
                level: AlertLevel::Warning,
                title: "Thin air".to_owned(),
                detail: "Without a helmet you lose health here. Is your helmet on?".to_owned(),
                params: BTreeMap::new(),
            });
        }
        if self.held("unbreathable", unbreathable, UNBREATHABLE_HOLD, now) {
            alerts.push(Alert {
                id: "unbreathable",
                level: AlertLevel::Warning,
                title: "Air not breathable".to_owned(),
                detail: "Is your helmet on?".to_owned(),
                params: BTreeMap::new(),
            });
        }
        alerts
    }

    /// Whether `active` has been true for at least `hold`.
    fn held(&mut self, id: &'static str, active: bool, hold: Duration, now: Instant) -> bool {
        if !active {
            self.since.remove(id);
            return false;
        }
        let since = *self.since.entry(id).or_insert(now);
        now.duration_since(since) >= hold
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock_scenarios::FrameBuilder;

    fn ids(alerts: &[Alert]) -> Vec<&'static str> {
        alerts.iter().map(|a| a.id).collect()
    }

    #[test]
    fn unbreathable_warns_after_a_moment() {
        let mut t = AlertTracker::default();
        let now = Instant::now();
        let outside = FrameBuilder::new().on_foot().air(false, 1.0).build();
        assert!(t.update(Some(&outside), Context::OnFoot, now).is_empty());
        let later = now + Duration::from_millis(600);
        assert_eq!(
            ids(&t.update(Some(&outside), Context::OnFoot, later)),
            ["unbreathable"]
        );
        let inside = FrameBuilder::new().on_foot().build();
        assert!(t.update(Some(&inside), Context::OnFoot, later).is_empty());
    }

    #[test]
    fn falling_oxygen_is_critical_and_ignores_a_single_glitch() {
        let mut t = AlertTracker::default();
        let now = Instant::now();
        let glitch = FrameBuilder::new().on_foot().air(true, 0.0).build();
        let fine = FrameBuilder::new().on_foot().build();
        assert!(t.update(Some(&glitch), Context::OnFoot, now).is_empty());
        assert!(
            t.update(
                Some(&fine),
                Context::OnFoot,
                now + Duration::from_millis(50)
            )
            .is_empty()
        );

        let choking = FrameBuilder::new().on_foot().air(false, 0.8).build();
        t.update(Some(&choking), Context::OnFoot, now);
        let alerts = t.update(
            Some(&choking),
            Context::OnFoot,
            now + Duration::from_secs(2),
        );
        assert_eq!(ids(&alerts), ["oxygen_low", "unbreathable"]);
        assert_eq!(alerts[0].level, AlertLevel::Critical);
        assert_eq!(alerts[0].title, "Oxygen 80%");
    }

    #[test]
    fn low_oxygen_in_breathable_air_is_no_alarm() {
        // Seen on a planet with a helmet: the gauge sits at ~0.6 for minutes while the air is
        // breathable (and at normal pressure).
        let mut t = AlertTracker::default();
        let now = Instant::now();
        let frame = FrameBuilder::new().on_foot().air(true, 0.6).build();
        t.update(Some(&frame), Context::OnFoot, now);
        assert!(
            t.update(Some(&frame), Context::OnFoot, now + Duration::from_secs(5))
                .is_empty()
        );
    }

    #[test]
    fn thin_air_warns() {
        // Yela: "breathable", 0.11 atm, health falling without a helmet.
        let mut t = AlertTracker::default();
        let now = Instant::now();
        let mut frame = FrameBuilder::new().on_foot().air(true, 0.55).build();
        frame
            .actor
            .as_mut()
            .unwrap()
            .vitals
            .as_mut()
            .unwrap()
            .pressure = 0.11;
        assert!(t.update(Some(&frame), Context::OnFoot, now).is_empty());
        let alerts = t.update(Some(&frame), Context::OnFoot, now + Duration::from_secs(2));
        assert_eq!(ids(&alerts), ["thin_air"]);
        assert_eq!(alerts[0].level, AlertLevel::Warning);
    }

    #[test]
    fn no_alerts_without_a_character() {
        let mut t = AlertTracker::default();
        let now = Instant::now();
        let frame = FrameBuilder::new().on_foot().air(false, 0.5).build();
        t.update(Some(&frame), Context::Loading, now);
        assert!(
            t.update(Some(&frame), Context::Loading, now + Duration::from_secs(5))
                .is_empty()
        );
    }
}
