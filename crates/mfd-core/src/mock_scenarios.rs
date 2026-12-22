//! Synthetic telemetry for development without the game.
//!
//! [`FrameBuilder`] makes single frames for tests. [`scenario`] makes a whole session, such as
//! `tour`: menu, loading, on foot, EVA, a ship with a quantum jump, a turret and a mining seat.
//! The frames feed `sc_telemetry_mock::MockServer`, so the app connects to them as to the game.

use std::f32::consts::TAU;

use sc_telemetry_proto::v1::{
    ActorContract, ActorCrewRole, ActorEnvironment, ActorFrame, ActorLocation,
    ActorLocomotionState, ActorOperatorMode, ActorState, ActorVitals, Availability,
    ContractDetails, ContractObjective, Countermeasures, EventsFrame, FrameHeader, GameDebugInfo,
    GameEvent, GameFrame, GameState, Gauge, LocationName, NetworkStats, QuantumTravelState,
    ServerPerformance, TelemetryStreamResponse, TurretFrame, VehicleAnnunciator,
    VehicleComponentDeploymentState, VehicleFlight, VehicleFlightInstruments,
    VehicleFlightSettings, VehicleFlightState, VehicleFrame, VehicleMasterMode,
    VehicleMasterModeState, VehiclePowerState, VehicleQuantumTravel, VehicleShields, VehicleState,
    VehicleThrusterBoost, VehicleType, VideoMemory, WeaponState, WeaponsFrame, WeaponsSettings,
    countermeasures::CountermeasureType, game_event::GameEventType,
    vehicle_annunciator::AnnunciatorState,
};

/// Frames per second of the generated scenarios; the game's default is 20.
pub const FPS: u32 = 20;
/// Names accepted by [`scenario`].
pub const SCENARIOS: &[&str] = &["tour", "quantum", "on-foot", "turret", "crew", "no-helmet"];

/// Builds one frame step by step. Each step adds the sub-frames of a situation.
#[derive(Clone, Debug, Default)]
pub struct FrameBuilder {
    frame: TelemetryStreamResponse,
}

fn loc(id: &str, name: &str) -> LocationName {
    LocationName {
        id: id.to_owned(),
        display_name: name.to_owned(),
    }
}

fn gauge(current: f32, max: f32) -> Option<Gauge> {
    Some(Gauge { current, max })
}

fn avail(active: bool) -> Option<Availability> {
    Some(Availability {
        enabled: true,
        active,
    })
}

impl FrameBuilder {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn header(mut self, sequence: u64, game_time_unix_ms: i64) -> Self {
        self.frame.header = Some(FrameHeader {
            sequence,
            game_time_unix_ms,
        });
        self
    }

    fn game_state(mut self, state: GameState) -> Self {
        self.frame.game = Some(GameFrame {
            state: state as i32,
            game_mode: match state {
                GameState::InGame => "SC_Default".into(),
                GameState::FrontEnd => "SC_Frontend".into(),
                _ => String::new(),
            },
            ..GameFrame::default()
        });
        self
    }

    #[must_use]
    pub fn menu(self) -> Self {
        self.game_state(GameState::FrontEnd)
    }

    #[must_use]
    pub fn loading(self) -> Self {
        self.game_state(GameState::Loading)
    }

    /// Debug statistics as the game sends them with its debug display info on; they drift with
    /// `seq` so the numbers move.
    #[must_use]
    pub fn debug_stats(mut self, seq: u64) -> Self {
        let w = (seq as f32 * 0.07).sin();
        let fps = 72.0 + 14.0 * w;
        self.frame.game.get_or_insert_with(GameFrame::default).debug = Some(GameDebugInfo {
            fps,
            frame_time_ms: 1000.0 / fps,
            main_thread_ms: 9.5 + 2.0 * w,
            render_thread_ms: 7.8 + 1.5 * w,
            gpu_ms: Some(11.2 + 2.5 * w),
            vram: Some(VideoMemory {
                used_mb: 9_420,
                budget_mb: 15_830,
            }),
            network: Some(NetworkStats {
                ping_ms: 38.0 + 6.0 * w,
                packet_loss_percent: 0.0,
                bits_per_second_in: 412_000,
                bits_per_second_out: 96_000,
            }),
            server: Some(ServerPerformance {
                fps: 24.0 + 4.0 * w,
                min_frame_time_ms: 31.0,
                max_frame_time_ms: 96.0,
                hitch_count: 3,
            }),
            universe_time_unix_ms: 2_955_000_000_000 + seq as i64 * 50,
            shard_id: Some("pub_euw1b_11295536_100".into()),
            shard_name: Some("EUW1B 100".into()),
        });
        self
    }

    /// Sets the game mode ("SC_Default", "SC_Frontend", "" while the game has not named it).
    #[must_use]
    pub fn game_mode(mut self, mode: &str) -> Self {
        if let Some(g) = self.frame.game.as_mut() {
            mode.clone_into(&mut g.game_mode);
        }
        self
    }

    #[must_use]
    pub fn in_game(self) -> Self {
        self.game_state(GameState::InGame)
    }

    fn actor(mut self, locomotion: ActorLocomotionState) -> Self {
        if self.frame.game.is_none() {
            self = self.in_game();
        }
        self.frame.actor = Some(ActorFrame {
            vitals: Some(ActorVitals {
                health: gauge(92.0, 100.0),
                oxygen: gauge(0.98, 1.0), // the game sends a 0-1 ratio
                hunger: gauge(61.0, 100.0),
                thirst: gauge(44.0, 100.0),
                body_temperature: gauge(36.9, 42.0),
                heart_rate: 78.0,
                gravity: 0.98,
                pressure: 1.0,
                intoxication_level: 0,
            }),
            state: Some(ActorState {
                locomotion: locomotion as i32,
                uec_balance: 1_284_550,
                location: Some(ActorLocation {
                    hierarchy: vec![
                        loc("Stanton", "Stanton"),
                        loc("Stanton2", "Crusader"),
                        loc("Orison", "Orison"),
                    ],
                    jurisdiction: Some(loc("Crusader", "Crusader Industries")),
                    armistice_zone: true,
                }),
                tracked_contract: Some(ActorContract {
                    revision: 3,
                    details: Some(ContractDetails {
                        contract_id: "mock-delivery".into(),
                        title: "Covalex: Local Delivery".into(),
                        giver_name: "Covalex Shipping".into(),
                        current_objective: Some(ContractObjective {
                            text: "Deliver 2/5 boxes to Seraphim Station".into(),
                        }),
                        objectives_completed: 2,
                        objectives_total: 5,
                        ends_at_unix_ms: None,
                    }),
                }),
                crime_stat: 0,
                player_name: "MockPilot".into(),
                ..ActorState::default()
            }),
            environment: Some(ActorEnvironment {
                external_temperature: 21.5,
                ambient_radiation_rate: 0.0,
                breathable_atmosphere: true,
            }),
        });
        self
    }

    fn actor_state(&mut self) -> &mut ActorState {
        self.frame
            .actor
            .as_mut()
            .and_then(|a| a.state.as_mut())
            .expect("actor() first")
    }

    #[must_use]
    pub fn on_foot(self) -> Self {
        self.actor(ActorLocomotionState::OnFoot)
    }

    /// Whether the air is breathable, and the blood oxygen ratio (0-1). After `on_foot()` & co.
    #[must_use]
    pub fn air(mut self, breathable: bool, oxygen: f32) -> Self {
        let actor = self.frame.actor.as_mut().expect("actor() first");
        if let Some(env) = actor.environment.as_mut() {
            env.breathable_atmosphere = breathable;
        }
        if let Some(v) = actor.vitals.as_mut() {
            v.oxygen = gauge(oxygen, 1.0);
            if !breathable {
                v.pressure = 0.0;
            }
        }
        self
    }

    #[must_use]
    pub fn eva(mut self) -> Self {
        self = self.actor(ActorLocomotionState::Eva);
        let actor = self.frame.actor.as_mut().unwrap();
        actor.environment = Some(ActorEnvironment {
            external_temperature: -270.0,
            ambient_radiation_rate: 0.02,
            breathable_atmosphere: false,
        });
        if let Some(v) = actor.vitals.as_mut() {
            v.gravity = 0.0;
            v.pressure = 0.0;
        }
        if let Some(l) = actor.state.as_mut().and_then(|s| s.location.as_mut()) {
            l.hierarchy.truncate(1);
            l.armistice_zone = false;
            l.jurisdiction = None;
        }
        self
    }

    fn seated(mut self, role: ActorCrewRole, seat: &str, mode: ActorOperatorMode) -> Self {
        self = self.actor(ActorLocomotionState::Seated);
        let state = self.actor_state();
        state.crew_role = role as i32;
        state.seat_name = seat.to_owned();
        state.operator_mode = Some(mode as i32);
        self
    }

    /// The pilot seat of a vehicle, with the vehicle frame and weapons.
    #[must_use]
    pub fn pilot(mut self, kind: VehicleType) -> Self {
        self = self.seated(ActorCrewRole::Pilot, "Pilot", ActorOperatorMode::Flight);
        self.frame.vehicle = Some(VehicleFrame {
            state: Some(vehicle_state(kind)),
        });
        self.frame.weapons = Some(weapons());
        self
    }

    #[must_use]
    pub fn turret(mut self) -> Self {
        self = self.seated(
            ActorCrewRole::Gunner,
            "Top Turret",
            ActorOperatorMode::Turret,
        );
        self.frame.turret = Some(TurretFrame {
            light_amplification: false,
        });
        self.frame.weapons = Some(weapons());
        self
    }

    #[must_use]
    pub fn crew(self, mode: ActorOperatorMode) -> Self {
        self.seated(ActorCrewRole::Crew, "Mining Station", mode)
    }

    /// Sets the quantum drive. `travel` is `(eta_seconds, remaining_distance_m)` while traveling.
    #[must_use]
    pub fn quantum(
        mut self,
        state: QuantumTravelState,
        spool: f32,
        calibration: f32,
        travel: Option<(f32, f64)>,
    ) -> Self {
        let vehicle = self.vehicle_mut();
        let targeted = matches!(
            state,
            QuantumTravelState::Aligning | QuantumTravelState::Traveling
        );
        vehicle.quantum_travel = Some(VehicleQuantumTravel {
            state: state as i32,
            spool_ratio: spool,
            calibration_ratio: calibration,
            destination: targeted.then(|| loc("Stanton3", "ArcCorp")),
            eta_seconds: travel.map(|t| t.0),
            remaining_distance_m: travel.map(|t| t.1),
        });
        self
    }

    fn vehicle_mut(&mut self) -> &mut VehicleState {
        self.frame
            .vehicle
            .as_mut()
            .and_then(|v| v.state.as_mut())
            .expect("pilot() first")
    }

    fn instruments_mut(&mut self) -> &mut VehicleFlightInstruments {
        self.vehicle_mut()
            .flight
            .as_mut()
            .and_then(|f| f.instruments.as_mut())
            .expect("pilot() first")
    }

    #[must_use]
    pub fn operator_mode(mut self, mode: ActorOperatorMode) -> Self {
        self.actor_state().operator_mode = Some(mode as i32);
        self
    }

    #[must_use]
    pub fn flight(mut self, speed: f32, altitude: Option<f32>, heading: f32) -> Self {
        let i = self.instruments_mut();
        i.speed = speed;
        i.altitude = altitude;
        i.radar_altitude = altitude.unwrap_or(0.0);
        i.heading = heading;
        self
    }

    /// Rate of climb (+) or descent (−) in m/s.
    #[must_use]
    pub fn climb(mut self, vertical_speed: f32) -> Self {
        self.instruments_mut().vertical_speed_indicator = vertical_speed;
        self
    }

    #[must_use]
    pub fn event(mut self, kind: GameEventType) -> Self {
        let events = self.frame.events.get_or_insert_with(EventsFrame::default);
        events.events.push(GameEvent {
            r#type: kind as i32,
        });
        self
    }

    #[must_use]
    pub fn build(self) -> TelemetryStreamResponse {
        self.frame
    }
}

fn vehicle_state(kind: VehicleType) -> VehicleState {
    let ship = kind == VehicleType::Spaceship;
    let nominal = AnnunciatorState::Nominal as i32;
    VehicleState {
        name: if ship {
            "Drake Cutlass Black".into()
        } else {
            "Tumbril Cyclone".into()
        },
        class_name: if ship {
            "DRAK_Cutlass_Black".into()
        } else {
            "TMBL_Cyclone".into()
        },
        manufacturer: if ship {
            "Drake Interplanetary".into()
        } else {
            "Tumbril".into()
        },
        r#type: kind as i32,
        lights_enabled: false,
        doors: None,
        annunciators: Some(VehicleAnnunciator {
            pwr: nominal,
            wpn: nominal,
            thr: nominal,
            shld: nominal,
            cool: nominal,
            qdrv: if ship {
                nominal
            } else {
                AnnunciatorState::Off as i32
            },
            radr: nominal,
            prox: AnnunciatorState::Off as i32,
            hit: AnnunciatorState::Off as i32,
            misl: AnnunciatorState::Off as i32,
        }),
        flight: Some(VehicleFlight {
            state: Some(VehicleFlightState {
                is_landed: false,
                gear: Some(VehicleComponentDeploymentState::Retracted as i32),
                vtol: None,
                transformation: None,
            }),
            settings: Some(VehicleFlightSettings {
                ifcs_coupled: avail(true),
                ifcs_esp: avail(true),
                ifcs_gravity_compensation: avail(true),
                ifcs_g_safe: avail(true),
                ifcs_cruise_mode: avail(false),
                ifcs_speed_limiter: avail(true),
                ifcs_proximity_assist: avail(true),
                ifcs_proximity_assist_landing: avail(true),
                ifcs_stability: avail(true),
                ifcs_core: avail(true),
                ifcs_wind_compensation: avail(true),
                ifcs_command_behaviour: avail(false),
                ..VehicleFlightSettings::default()
            }),
            instruments: Some(VehicleFlightInstruments {
                speed: 0.0,
                hydrogen_fuel: 0.82,
                quantum_fuel: ship.then_some(0.67),
                g_meter: Some(Gauge {
                    current: 1.0,
                    max: 3.2,
                }),
                boost: Some(VehicleThrusterBoost {
                    engaged: false,
                    output: 0.0,
                    reserves: 1.0,
                    critical: false,
                }),
                altitude: None,
                radar_altitude: 0.0,
                vertical_speed_indicator: 0.0,
                atmospheric_density: 0.0,
                heading: 0.0,
            }),
        }),
        power: Some(VehiclePowerState {
            powerplants: true,
            engines: true,
            weapons: true,
            coolers: true,
            life_support: true,
            gravity_generators: true,
            sensors: true,
            shield_generators: ship,
            shield_emitters: ship,
        }),
        shields: ship.then(|| VehicleShields {
            level: 0.94,
            faces: vec![1.0, 0.88],
        }),
        health: Some(0.97),
        master_mode: ship.then_some(VehicleMasterModeState {
            mode: VehicleMasterMode::Navigation as i32,
            spooled: true,
        }),
        quantum_travel: ship.then(|| VehicleQuantumTravel {
            state: QuantumTravelState::Idle as i32,
            ..VehicleQuantumTravel::default()
        }),
    }
}

fn weapons() -> WeaponsFrame {
    let weapon = |name: &str| WeaponState {
        name: name.to_owned(),
        is_powered: true,
        ready_to_fire: true,
        contained_in_preset: true,
    };
    WeaponsFrame {
        settings: Some(WeaponsSettings {
            use_lag_pips: true,
            ..WeaponsSettings::default()
        }),
        preset_index: 0,
        preset_name: "All Weapons".into(),
        // Entity names, as Star Citizen 5.0 sends them.
        weapons: vec![
            weapon("KLWE_LaserRepeater_S3_100000000101"),
            weapon("KLWE_LaserRepeater_S3_100000000102"),
            weapon("BEHR_LaserCannon_S2_100000000103"),
        ],
        countermeasures: vec![
            Countermeasures {
                r#type: CountermeasureType::Decoy as i32,
                amount: 24,
            },
            Countermeasures {
                r#type: CountermeasureType::Noise as i32,
                amount: 8,
            },
        ],
    }
}

/// Generates a scenario by name, see [`SCENARIOS`]. `None` for an unknown name.
#[must_use]
pub fn scenario(name: &str) -> Option<Vec<TelemetryStreamResponse>> {
    let mut g = Gen::default();
    match name {
        "tour" => {
            for _ in 0..5 {
                g.tour();
            }
        }
        "quantum" => {
            for _ in 0..10 {
                g.ship_with_jump(4.0);
            }
        }
        "on-foot" => g.phase(600.0, |_, b| b.on_foot()),
        "no-helmet" => g.no_helmet(),
        "turret" => g.phase(600.0, |_, b| b.turret()),
        "crew" => g.phase(600.0, |_, b| b.crew(ActorOperatorMode::Salvage)),
        _ => return None,
    }
    Some(g.frames)
}

/// Keeps the sequence and the clock across phases.
struct Gen {
    frames: Vec<TelemetryStreamResponse>,
    seq: u64,
    time_ms: i64,
}

impl Default for Gen {
    fn default() -> Self {
        // A fixed start time keeps the generated frames the same on every run.
        Self {
            frames: Vec::new(),
            seq: 1,
            time_ms: 1_798_000_000_000,
        }
    }
}

impl Gen {
    /// Adds `seconds` of frames. `make` gets the phase progress from 0 to 1 and a builder.
    fn phase(&mut self, seconds: f32, make: impl Fn(f32, FrameBuilder) -> FrameBuilder) {
        let count = (seconds * FPS as f32).round().max(1.0) as u32;
        for i in 0..count {
            let t = i as f32 / count as f32;
            let builder = FrameBuilder::new().header(self.seq, self.time_ms);
            self.frames
                .push(make(t, builder).debug_stats(self.seq).build());
            self.seq += 1;
            self.time_ms += i64::from(1000 / FPS);
        }
    }

    /// One event on the next frame, on top of the situation that `make` builds.
    fn event(&mut self, kind: GameEventType, make: impl Fn(FrameBuilder) -> FrameBuilder) {
        self.phase(1.0 / FPS as f32, |_, b| make(b).event(kind));
    }

    /// Walks out of an airlock without a helmet: the air turns unbreathable, blood oxygen falls,
    /// and recovers back inside. Then repeats.
    fn no_helmet(&mut self) {
        for _ in 0..20 {
            self.phase(5.0, |_, b| b.on_foot());
            self.phase(3.0, |_, b| b.on_foot().air(false, 1.0));
            self.phase(8.0, |t, b| b.on_foot().air(false, 1.0 - 0.6 * t));
            self.phase(4.0, |t, b| b.on_foot().air(true, 0.4 + 0.6 * t));
        }
    }

    fn tour(&mut self) {
        self.phase(3.0, |_, b| b.menu());
        // Into the universe as 5.0 loads it: unnamed at first, then SC_Default.
        self.phase(2.0, |_, b| b.loading());
        self.phase(2.0, |_, b| b.loading().game_mode("SC_Default"));
        self.event(GameEventType::ActorSpawn, FrameBuilder::on_foot);
        self.phase(8.0, |t, b| {
            let mut b = b.on_foot();
            if let Some(v) = b.frame.actor.as_mut().and_then(|a| a.vitals.as_mut()) {
                v.heart_rate = 78.0 + 20.0 * (t * TAU).sin().abs();
            }
            b
        });
        self.phase(5.0, |_, b| b.eva());
        self.event(GameEventType::ActorEnterSeat, |b| {
            b.pilot(VehicleType::Spaceship)
        });
        self.ship_with_jump(1.0);
        self.event(GameEventType::ActorLeaveSeat, FrameBuilder::on_foot);
        self.phase(2.0, |_, b| b.on_foot());
        self.event(GameEventType::ActorEnterSeat, FrameBuilder::turret);
        self.phase(8.0, |_, b| b.turret());
        self.event(GameEventType::ActorEnterSeat, |b| {
            b.crew(ActorOperatorMode::Mining)
        });
        self.phase(6.0, |_, b| b.crew(ActorOperatorMode::Mining));
        self.event(GameEventType::ActorEnterSeat, |b| {
            b.pilot(VehicleType::Ground)
        });
        self.phase(8.0, |t, b| {
            b.pilot(VehicleType::Ground)
                .flight(14.0 + 4.0 * t, Some(180.0), 90.0 + 40.0 * t)
                .climb(-2.5 * (t * std::f32::consts::TAU).sin())
        });
        self.event(GameEventType::ActorLeaveSeat, FrameBuilder::on_foot);
    }

    /// Flight, then a jump as Star Citizen 5.0 sends it (see `context::quantum_phase`):
    /// spool and calibration in IDLE in quantum navigation mode, the destination only while
    /// traveling, and a fresh spool-up during cooldown. `scale` stretches the phases.
    fn ship_with_jump(&mut self, scale: f32) {
        const DIST: f64 = 4.4e10; // ~44 Gm, like the jump in a real capture
        const TRAVEL_S: f32 = 20.0;
        fn qt_nav(b: FrameBuilder) -> FrameBuilder {
            b.pilot(VehicleType::Spaceship)
                .operator_mode(ActorOperatorMode::QuantumNavigation)
                .flight(200.0, None, 291.0)
        }
        self.phase(6.0 * scale, |t, b| {
            b.pilot(VehicleType::Spaceship)
                .flight(
                    80.0 + 120.0 * t,
                    Some(4200.0 + 3000.0 * t),
                    270.0 + 20.0 * t,
                )
                .climb(3000.0 / (6.0 * scale))
                .quantum(QuantumTravelState::Idle, 0.0, 0.0, None)
        });
        self.phase(1.5 * scale, |t, b| {
            qt_nav(b).quantum(QuantumTravelState::Idle, t, 0.0, None)
        });
        self.phase(1.0 * scale, |_, b| {
            qt_nav(b).quantum(QuantumTravelState::Idle, 1.0, 0.0, None)
        });
        self.phase(1.5 * scale, |t, b| {
            qt_nav(b).quantum(QuantumTravelState::Idle, 1.0, t, None)
        });
        self.phase(TRAVEL_S * scale, |t, b| {
            // Slow start and end, fast middle, like a real jump.
            let travelled = 0.5 - 0.5 * f64::from((t * std::f32::consts::PI).cos());
            let eta = TRAVEL_S * scale * (1.0 - t);
            b.pilot(VehicleType::Spaceship)
                .operator_mode(ActorOperatorMode::QuantumNavigation)
                .flight(1.5e8 * (t * std::f32::consts::PI).sin(), None, 291.0)
                .quantum(
                    QuantumTravelState::Traveling,
                    1.0,
                    1.0,
                    Some((eta, DIST * (1.0 - travelled))),
                )
        });
        self.phase(4.0 * scale, |t, b| {
            qt_nav(b).flight(150.0, None, 291.0).quantum(
                QuantumTravelState::Cooldown,
                t,
                (t * 1.5 - 0.5).clamp(0.0, 1.0),
                None,
            )
        });
        self.phase(3.0 * scale, |_, b| {
            b.pilot(VehicleType::Spaceship)
                .flight(150.0, None, 291.0)
                .quantum(QuantumTravelState::Idle, 1.0, 0.0, None)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::{Context, classify};

    #[test]
    fn tour_visits_every_context() {
        let frames = scenario("tour").unwrap();
        let seen: std::collections::HashSet<_> = frames
            .iter()
            .map(|f| format!("{:?}", classify(f).0))
            .collect();
        for want in [
            Context::Menu,
            Context::Loading,
            Context::OnFoot,
            Context::Eva,
            Context::Turret,
            Context::Crew,
        ] {
            assert!(seen.contains(&format!("{want:?}")), "tour misses {want:?}");
        }
        assert!(seen.iter().any(|s| s.contains("Ship")));
        assert!(seen.iter().any(|s| s.contains("Ground")));
    }

    #[test]
    fn sequences_increase() {
        let frames = scenario("quantum").unwrap();
        assert!(frames.windows(2).all(|w| {
            w[1].header.as_ref().unwrap().sequence == w[0].header.as_ref().unwrap().sequence + 1
        }));
    }

    #[test]
    fn unknown_scenario() {
        assert!(scenario("nope").is_none());
    }
}
