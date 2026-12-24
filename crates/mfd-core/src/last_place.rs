//! Remembers the last exact place. Aboard a ship the game only names the star system, even while
//! the ship still stands in its hangar; the place comes back once the player leaves the ship.

use std::time::Instant;

use sc_telemetry_proto::v1::{LocationName, QuantumTravelState, TelemetryStreamResponse};
use serde::Serialize;

/// Where the player was last, as far as the game said.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LastPlace {
    pub name: String,
    /// Seconds since the game last named it, or since the jump there ended.
    pub age_s: u64,
}

/// A jump counts as finished when no more than this share of its length was left. One that ends
/// earlier was aborted: the ship is somewhere in between.
const ARRIVED: f64 = 0.05;

#[derive(Debug, Default)]
pub struct PlaceMemory {
    /// Record name of the star system the place is in.
    system: Option<String>,
    shard: Option<String>,
    place: Option<(String, Instant)>,
    jump: Option<Jump>,
}

#[derive(Debug, Default)]
struct Jump {
    destination: Option<String>,
    total_m: f64,
    /// `None` until the game sends it, and again once it clears it: then the jump was aborted.
    remaining_m: Option<f64>,
}

impl PlaceMemory {
    /// The remembered place, only while the game names nothing but the star system.
    pub fn update(&mut self, frame: &TelemetryStreamResponse, now: Instant) -> Option<LastPlace> {
        let shard = frame
            .game
            .as_ref()
            .and_then(|g| g.debug.as_ref())
            .and_then(|d| d.shard_id.as_ref());
        if let Some(shard) = shard
            && self.shard.as_ref() != Some(shard)
        {
            if self.shard.is_some() {
                self.forget();
            }
            self.shard = Some(shard.clone());
        }

        let hierarchy: &[LocationName] = frame
            .actor
            .as_ref()
            .and_then(|a| a.state.as_ref())
            .and_then(|s| s.location.as_ref())
            .map_or(&[], |l| &l.hierarchy);
        if let Some(system) = hierarchy.first()
            && self.system.as_ref() != Some(&system.id)
        {
            self.forget();
            self.system = Some(system.id.clone());
        }

        if let Some(name) = self.arrival(frame) {
            self.place = Some((name, now));
        }
        match hierarchy {
            [] => None,
            [_] => self.place.as_ref().map(|(name, since)| LastPlace {
                name: name.clone(),
                age_s: now.duration_since(*since).as_secs(),
            }),
            [.., last] => {
                if !last.display_name.is_empty() {
                    self.place = Some((last.display_name.clone(), now));
                }
                None
            }
        }
    }

    fn forget(&mut self) {
        self.place = None;
        self.jump = None;
    }

    /// The destination of a quantum jump, in the frame in which it has ended there.
    fn arrival(&mut self, frame: &TelemetryStreamResponse) -> Option<String> {
        let traveling = frame
            .vehicle
            .as_ref()
            .and_then(|v| v.state.as_ref())
            .and_then(|s| s.quantum_travel.as_ref())
            .filter(|q| q.state == QuantumTravelState::Traveling as i32);
        let Some(qt) = traveling else {
            let jump = self.jump.take()?;
            let arrived = jump
                .remaining_m
                .is_some_and(|r| r <= jump.total_m * ARRIVED);
            return jump.destination.filter(|_| arrived);
        };
        let jump = self.jump.get_or_insert_default();
        if let Some(d) = &qt.destination
            && !d.display_name.is_empty()
        {
            jump.destination = Some(d.display_name.clone());
        }
        jump.remaining_m = qt.remaining_distance_m.filter(|r| r.is_finite());
        jump.total_m = jump.total_m.max(jump.remaining_m.unwrap_or(0.0));
        None
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use sc_telemetry_proto::v1::VehicleType;

    use super::*;
    use crate::mock_scenarios::FrameBuilder;

    /// On foot in Orison, with the whole path.
    fn outside() -> TelemetryStreamResponse {
        FrameBuilder::new().on_foot().build()
    }

    fn only_system(mut frame: TelemetryStreamResponse) -> TelemetryStreamResponse {
        let state = frame.actor.as_mut().unwrap().state.as_mut().unwrap();
        state.location.as_mut().unwrap().hierarchy.truncate(1);
        frame
    }

    fn aboard() -> TelemetryStreamResponse {
        only_system(FrameBuilder::new().pilot(VehicleType::Spaceship).build())
    }

    fn jumping(remaining_m: Option<f64>) -> TelemetryStreamResponse {
        let travel = remaining_m.map(|r| (5.0, r));
        only_system(
            FrameBuilder::new()
                .pilot(VehicleType::Spaceship)
                .quantum(QuantumTravelState::Traveling, 1.0, 1.0, travel)
                .build(),
        )
    }

    fn name(place: Option<LastPlace>) -> Option<String> {
        place.map(|p| p.name)
    }

    #[test]
    fn keeps_the_place_after_boarding() {
        let mut m = PlaceMemory::default();
        let t = Instant::now();
        // Nothing known yet, and nothing to add while the game names the place itself.
        assert_eq!(m.update(&aboard(), t), None);
        assert_eq!(m.update(&outside(), t), None);
        assert_eq!(
            m.update(&aboard(), t + Duration::from_secs(120)),
            Some(LastPlace {
                name: "Orison".into(),
                age_s: 120
            })
        );
        // Outside again the game's own answer counts, and the age starts anew.
        assert_eq!(m.update(&outside(), t + Duration::from_secs(130)), None);
        let place = m.update(&aboard(), t + Duration::from_secs(131));
        assert_eq!(place.unwrap().age_s, 1);
    }

    #[test]
    fn a_finished_jump_replaces_the_place() {
        let mut m = PlaceMemory::default();
        let t = Instant::now();
        m.update(&outside(), t);
        m.update(&jumping(Some(1.0e9)), t);
        assert_eq!(
            name(m.update(&jumping(Some(1.0e6)), t)).as_deref(),
            Some("Orison")
        );
        let later = t + Duration::from_secs(60);
        let place = m.update(&aboard(), later).unwrap();
        assert_eq!((place.name.as_str(), place.age_s), ("ArcCorp", 0));
    }

    #[test]
    fn an_aborted_jump_does_not() {
        for last in [Some(6.0e8), None] {
            let mut m = PlaceMemory::default();
            let t = Instant::now();
            m.update(&outside(), t);
            m.update(&jumping(Some(1.0e9)), t);
            m.update(&jumping(last), t);
            assert_eq!(name(m.update(&aboard(), t)).as_deref(), Some("Orison"));
        }
    }

    #[test]
    fn another_system_or_shard_forgets_it() {
        let t = Instant::now();
        let mut m = PlaceMemory::default();
        m.update(&outside(), t);
        let mut nyx = aboard();
        let state = nyx.actor.as_mut().unwrap().state.as_mut().unwrap();
        state.location.as_mut().unwrap().hierarchy[0].id = "NyxSolarSystem".into();
        assert_eq!(m.update(&nyx, t), None);
        assert_eq!(m.update(&aboard(), t), None);

        let on_shard = |mut f: TelemetryStreamResponse, id: &str| {
            f.game = FrameBuilder::new().debug_stats(1).build().game;
            let debug = f.game.as_mut().unwrap().debug.as_mut().unwrap();
            debug.shard_id = Some(id.into());
            f
        };
        let mut m = PlaceMemory::default();
        m.update(&on_shard(outside(), "a"), t);
        assert!(m.update(&on_shard(aboard(), "a"), t).is_some());
        // Not every frame names the shard.
        assert!(m.update(&aboard(), t).is_some());
        assert_eq!(m.update(&on_shard(aboard(), "b"), t), None);
    }

    #[test]
    fn an_unknown_location_stays_unknown() {
        let mut m = PlaceMemory::default();
        let t = Instant::now();
        m.update(&outside(), t);
        let mut unknown = aboard();
        unknown
            .actor
            .as_mut()
            .unwrap()
            .state
            .as_mut()
            .unwrap()
            .location = None;
        assert_eq!(m.update(&unknown, t), None);
        assert!(m.update(&aboard(), t).is_some());
    }
}
