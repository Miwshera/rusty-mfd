//! Works out what the player is doing, so the UI can switch to the matching screen.
//!
//! [`classify`] maps one frame to a [`Context`]. [`ContextEngine`] adds a debounce: a new context
//! must hold for [`DEBOUNCE`] before it replaces the current one, except after a seat, spawn or
//! death event, which switch at once.

use std::time::{Duration, Instant};

use sc_telemetry_client::ConnectionStatus;
use sc_telemetry_proto::v1::{
    ActorCrewRole, ActorLocomotionState, ActorOperatorMode, GameState, QuantumTravelState,
    TelemetryStreamResponse, VehicleType, game_event::GameEventType,
};
use serde::Serialize;

/// How long a new context must hold before the UI switches to it.
pub const DEBOUNCE: Duration = Duration::from_millis(300);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VehicleKind {
    Ship,
    Ground,
    Gravlev,
    Boat,
    Unknown,
}

/// The main situation of the player. Each one has its own screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Context {
    /// No connection to the game.
    Offline,
    /// Dialling the game.
    Connecting,
    /// The game rejected the passphrase.
    AuthFailed,
    /// Main menu or no game session.
    Menu,
    /// Loading screen.
    Loading,
    /// In game, but no player character (for example right after loading or while dead).
    NoCharacter,
    OnFoot,
    Eva,
    /// Flying or driving a vehicle.
    Pilot {
        vehicle: VehicleKind,
    },
    /// Operating a manned turret.
    Turret,
    /// Another seat: co-pilot, engineer, remote turret, mining or salvage station.
    Crew,
    /// Seated outside a vehicle frame, for example a chair or bed.
    Seated,
}

impl Context {
    /// A context that depends only on the connection, not on frame data.
    #[must_use]
    pub fn is_connection_state(self) -> bool {
        matches!(self, Self::Offline | Self::Connecting | Self::AuthFailed)
    }
}

/// The quantum drive phase, while it does something worth a screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QuantumPhase {
    Aligning,
    Traveling,
    Cooldown,
}

/// Where a loading screen leads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LoadTarget {
    /// The main menu: at game start, or back from a game.
    Menu,
    /// The persistent universe.
    Universe,
    /// A game whose mode the game has not named yet (or another mode, such as Arena Commander).
    Game,
}

/// The game mode of the main menu, and of the persistent universe.
const MENU_MODE: &str = "SC_Frontend";
const UNIVERSE_MODE: &str = "SC_Default";

/// What the game did before a load. That decides where the load leads: from the main menu into
/// a game, from anywhere else into the main menu. The game mode only tells which game, and only
/// part of the way in (Star Citizen 5.0: the first 12–16 s of a load into the universe have no
/// mode); it may also still name the mode being left, so it never turns the direction around.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BeforeLoad {
    /// Front end without the menu mode, on the way to the main menu: the game is starting, or
    /// has just left a game (the black screen after "Exit to menu"). Shown as loading the menu.
    Starting,
    /// In the main menu.
    Menu,
    InGame,
}

fn load_target(mode: &str, before: Option<BeforeLoad>) -> Option<LoadTarget> {
    match (before, mode) {
        (Some(BeforeLoad::Menu), UNIVERSE_MODE) => Some(LoadTarget::Universe),
        (Some(BeforeLoad::Menu), _) => Some(LoadTarget::Game),
        (Some(BeforeLoad::Starting | BeforeLoad::InGame), _) => Some(LoadTarget::Menu),
        // Started during a load: only the mode can tell.
        (None, MENU_MODE) => Some(LoadTarget::Menu),
        (None, UNIVERSE_MODE) => Some(LoadTarget::Universe),
        (None, _) => None,
    }
}

/// Details that refine the context without switching the screen.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct SubState {
    pub quantum: Option<QuantumPhase>,
    /// While loading: where to, if known.
    pub loading: Option<LoadTarget>,
    /// The operator mode of the seat, such as `MINING`, without the type prefix.
    pub operator_mode: Option<&'static str>,
    /// The pause menu is open.
    pub menu_open: bool,
}

fn operator_mode_name(mode: ActorOperatorMode) -> Option<&'static str> {
    Some(match mode {
        ActorOperatorMode::Unspecified => return None,
        ActorOperatorMode::Inactive => "INACTIVE",
        ActorOperatorMode::Flight => "FLIGHT",
        ActorOperatorMode::Combat => "COMBAT",
        ActorOperatorMode::Turret => "TURRET",
        ActorOperatorMode::Missile => "MISSILE",
        ActorOperatorMode::Scanning => "SCANNING",
        ActorOperatorMode::Mining => "MINING",
        ActorOperatorMode::QuantumNavigation => "QUANTUM_NAVIGATION",
        ActorOperatorMode::Refuel => "REFUEL",
        ActorOperatorMode::Salvage => "SALVAGE",
    })
}

fn vehicle_kind(raw: i32) -> VehicleKind {
    match VehicleType::try_from(raw) {
        Ok(VehicleType::Spaceship) => VehicleKind::Ship,
        Ok(VehicleType::Ground) => VehicleKind::Ground,
        Ok(VehicleType::Gravlev) => VehicleKind::Gravlev,
        Ok(VehicleType::Boat) => VehicleKind::Boat,
        _ => VehicleKind::Unknown,
    }
}

/// The quantum phase worth a screen.
///
/// Observed in Star Citizen 5.0: `ALIGNING` lasts only a fraction of a second right before the
/// jump. Spooling and calibration run in `IDLE` while the seat is in quantum navigation mode; the
/// destination appears at the earliest with `ALIGNING`, and not for every target. `COOLDOWN` is
/// often only a frame or two; the snapshot stretches it until the drive has spooled up again.
fn quantum_phase(
    qt: &sc_telemetry_proto::v1::VehicleQuantumTravel,
    operator_mode: Option<ActorOperatorMode>,
) -> Option<QuantumPhase> {
    match QuantumTravelState::try_from(qt.state) {
        Ok(QuantumTravelState::Traveling) => Some(QuantumPhase::Traveling),
        Ok(QuantumTravelState::Cooldown) => Some(QuantumPhase::Cooldown),
        Ok(QuantumTravelState::Aligning) => Some(QuantumPhase::Aligning),
        Ok(QuantumTravelState::Idle)
            if operator_mode == Some(ActorOperatorMode::QuantumNavigation)
                || qt.calibration_ratio > 0.0 =>
        {
            Some(QuantumPhase::Aligning)
        }
        _ => None,
    }
}

/// Maps the connection status alone. `None` means "connected, ask the frame".
#[must_use]
pub fn from_status(status: &ConnectionStatus) -> Option<Context> {
    match status {
        ConnectionStatus::Connected | ConnectionStatus::Stale => None,
        ConnectionStatus::Connecting => Some(Context::Connecting),
        ConnectionStatus::Unauthenticated => Some(Context::AuthFailed),
        ConnectionStatus::Disconnected { .. } => Some(Context::Offline),
    }
}

/// Classifies one frame of a live connection.
#[must_use]
pub fn classify(frame: &TelemetryStreamResponse) -> (Context, SubState) {
    let mut sub = SubState::default();
    let game = frame.game.as_ref();
    sub.menu_open = game.is_some_and(|g| g.menu_open);

    match game.map(|g| GameState::try_from(g.state)) {
        Some(Ok(GameState::FrontEnd)) => return (Context::Menu, sub),
        Some(Ok(GameState::Loading)) => return (Context::Loading, sub),
        // In game, or a game that does not report its state: go by the sub-frames.
        _ => {}
    }

    let actor_state = frame.actor.as_ref().and_then(|a| a.state.as_ref());
    let operator_mode = actor_state
        .and_then(|s| s.operator_mode)
        .and_then(|m| ActorOperatorMode::try_from(m).ok());
    sub.operator_mode = operator_mode.and_then(operator_mode_name);

    let vehicle_state = frame.vehicle.as_ref().and_then(|v| v.state.as_ref());
    if let Some(qt) = vehicle_state.and_then(|v| v.quantum_travel.as_ref()) {
        sub.quantum = quantum_phase(qt, operator_mode);
    }

    let role = actor_state.map(|s| ActorCrewRole::try_from(s.crew_role).unwrap_or_default());
    let locomotion =
        actor_state.map(|s| ActorLocomotionState::try_from(s.locomotion).unwrap_or_default());

    // Turret first: a turret seat can also carry a vehicle frame.
    if frame.turret.is_some() || role == Some(ActorCrewRole::Gunner) {
        return (Context::Turret, sub);
    }
    if let Some(vehicle) = vehicle_state {
        // The game sends the vehicle frame while the player controls a vehicle. Without an actor
        // frame we still assume the pilot seat.
        if matches!(
            role,
            None | Some(ActorCrewRole::Pilot | ActorCrewRole::Unspecified)
        ) {
            return (
                Context::Pilot {
                    vehicle: vehicle_kind(vehicle.r#type),
                },
                sub,
            );
        }
        return (Context::Crew, sub);
    }
    let context = match (locomotion, role) {
        (None, _) => Context::NoCharacter,
        // The driver's seat of a vehicle the game sends no vehicle frame for (seen with the
        // Anvil Ballista): still the driver. The seat name tells which vehicle it is.
        (Some(ActorLocomotionState::Seated), Some(ActorCrewRole::Pilot)) => Context::Pilot {
            vehicle: VehicleKind::Unknown,
        },
        (Some(ActorLocomotionState::Seated), Some(ActorCrewRole::Crew)) => Context::Crew,
        (Some(ActorLocomotionState::Seated), _) => Context::Seated,
        (Some(ActorLocomotionState::Eva), _) => Context::Eva,
        (Some(ActorLocomotionState::OnFoot | ActorLocomotionState::Unspecified), _) => {
            Context::OnFoot
        }
    };
    (context, sub)
}

/// True when the frame carries an event after which the context should switch at once.
#[must_use]
pub fn has_switch_event(frame: &TelemetryStreamResponse) -> bool {
    frame.events.as_ref().is_some_and(|e| {
        e.events.iter().any(|ev| {
            matches!(
                GameEventType::try_from(ev.r#type),
                Ok(GameEventType::ActorEnterSeat
                    | GameEventType::ActorLeaveSeat
                    | GameEventType::ActorSpawn
                    | GameEventType::ActorRespawn
                    | GameEventType::ActorDead
                    | GameEventType::ActorDowned)
            )
        })
    })
}

/// Debounces [`classify`] over time.
#[derive(Debug)]
pub struct ContextEngine {
    current: Context,
    pending: Option<(Context, Instant)>,
    /// After a switch event, the next differing classification switches at once, for a short while.
    fast_until: Option<Instant>,
    /// The game state before the current load, see [`BeforeLoad`].
    before_load: Option<BeforeLoad>,
    /// The last game state and mode, to log their changes.
    last_game: Option<(i32, String)>,
}

impl Default for ContextEngine {
    fn default() -> Self {
        Self {
            current: Context::Offline,
            pending: None,
            fast_until: None,
            before_load: None,
            last_game: None,
        }
    }
}

impl ContextEngine {
    #[must_use]
    pub fn current(&self) -> Context {
        self.current
    }

    /// Feeds the connection status and the newest frame (if connected) at time `now`.
    /// Returns the debounced context and the sub-state of this frame.
    pub fn update(
        &mut self,
        status: &ConnectionStatus,
        frame: Option<&TelemetryStreamResponse>,
        now: Instant,
    ) -> (Context, SubState) {
        let (candidate, sub, immediate) = match (from_status(status), frame) {
            (Some(ctx), _) => (ctx, SubState::default(), true),
            (None, None) => (Context::Connecting, SubState::default(), true),
            (None, Some(frame)) => {
                if has_switch_event(frame) {
                    self.fast_until = Some(now + Duration::from_secs(2));
                }
                let (mut ctx, mut sub) = classify(frame);
                sub.loading = self.track_loading(frame);
                // On the way to the main menu but not loading yet: it is loading all the same.
                if ctx == Context::Menu && self.before_load == Some(BeforeLoad::Starting) {
                    ctx = Context::Loading;
                    sub.loading = Some(LoadTarget::Menu);
                }
                // Leaving or entering a connection state is never debounced.
                let fast = self.fast_until.is_some_and(|t| now < t);
                (ctx, sub, fast || self.current.is_connection_state())
            }
        };
        self.step(candidate, immediate, now);
        (self.current, sub)
    }

    /// Remembers what the game does outside loads; during one, says where it leads.
    fn track_loading(&mut self, frame: &TelemetryStreamResponse) -> Option<LoadTarget> {
        let game = frame.game.as_ref()?;
        let mode = game.game_mode.as_str();
        if self
            .last_game
            .as_ref()
            .is_none_or(|(s, m)| *s != game.state || m != mode)
        {
            tracing::info!(state = ?game.state(), mode, before = ?self.before_load, "game state");
            self.last_game = Some((game.state, mode.to_owned()));
        }
        match GameState::try_from(game.state) {
            Ok(GameState::Loading) => return load_target(mode, self.before_load),
            Ok(GameState::FrontEnd) if mode == MENU_MODE => {
                self.before_load = Some(BeforeLoad::Menu)
            }
            // The menu sends one frame without its mode right before it loads a game (5.0): it
            // stays the menu.
            Ok(GameState::FrontEnd) if self.before_load != Some(BeforeLoad::Menu) => {
                self.before_load = Some(BeforeLoad::Starting);
            }
            Ok(GameState::InGame) => self.before_load = Some(BeforeLoad::InGame),
            _ => {}
        }
        None
    }

    fn step(&mut self, candidate: Context, immediate: bool, now: Instant) {
        if candidate == self.current {
            self.pending = None;
            return;
        }
        if immediate {
            self.switch(candidate);
            return;
        }
        match self.pending {
            Some((ctx, since)) if ctx == candidate => {
                if now.duration_since(since) >= DEBOUNCE {
                    self.switch(candidate);
                }
            }
            _ => self.pending = Some((candidate, now)),
        }
    }

    fn switch(&mut self, to: Context) {
        tracing::debug!(from = ?self.current, ?to, "context switch");
        self.current = to;
        self.pending = None;
        self.fast_until = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock_scenarios::FrameBuilder;

    fn ctx(f: &TelemetryStreamResponse) -> Context {
        classify(f).0
    }

    #[test]
    fn menu_and_loading() {
        assert_eq!(ctx(&FrameBuilder::new().menu().build()), Context::Menu);
        assert_eq!(
            ctx(&FrameBuilder::new().loading().build()),
            Context::Loading
        );
    }

    /// The loads of a real Star Citizen 5.0 session: game start, into the universe, back to the
    /// menu. The mode comes only part of the way into a load.
    #[test]
    fn loading_knows_where_it_leads() {
        let mut now = Instant::now();
        let mut e = ContextEngine::default();
        // Each frame twice, past the debounce, as a steady game would send it.
        let mut step = |b: FrameBuilder| {
            let frame = b.build();
            e.update(&ConnectionStatus::Connected, Some(&frame), now);
            now += DEBOUNCE * 2;
            let (ctx, sub) = e.update(&ConnectionStatus::Connected, Some(&frame), now);
            (ctx == Context::Loading, sub.loading)
        };
        use LoadTarget::{Game, Menu, Universe};
        let f = FrameBuilder::new;
        let loading = |t| (true, Some(t));
        let shown = (false, None);
        assert_eq!(
            step(f().loading()),
            (true, None),
            "started during a load: unknown"
        );
        assert_eq!(
            step(f().loading().game_mode(UNIVERSE_MODE)),
            loading(Universe),
            "the mode tells"
        );
        // Game start: the front end without a mode is the way to the menu.
        assert_eq!(step(f().menu().game_mode("")), loading(Menu));
        assert_eq!(step(f().loading()), loading(Menu));
        assert_eq!(step(f().loading().game_mode(MENU_MODE)), loading(Menu));
        assert_eq!(step(f().menu()), shown);
        // Into the universe (5.0 session of 2026-12-22): one frame without a mode first.
        assert_eq!(
            step(f().menu().game_mode("")),
            shown,
            "the menu, for one frame without its mode"
        );
        assert_eq!(step(f().loading()), loading(Game));
        assert_eq!(
            step(f().loading().game_mode(MENU_MODE)),
            loading(Game),
            "the mode being left does not turn it around"
        );
        assert_eq!(
            step(f().loading().game_mode(UNIVERSE_MODE)),
            loading(Universe)
        );
        assert_eq!(step(f().in_game()), (false, None));
        // "Exit to menu": a black front end, then the load.
        assert_eq!(step(f().menu().game_mode(UNIVERSE_MODE)), loading(Menu));
        assert_eq!(step(f().menu().game_mode("")), loading(Menu));
        assert_eq!(step(f().loading()), loading(Menu));
        assert_eq!(
            step(f().loading().game_mode(UNIVERSE_MODE)),
            loading(Menu),
            "nor the universe being left"
        );
        assert_eq!(step(f().menu()), shown);
        assert_eq!(step(f().loading().game_mode("EA_Duel")), loading(Game));
    }

    #[test]
    fn on_foot_and_eva() {
        assert_eq!(ctx(&FrameBuilder::new().on_foot().build()), Context::OnFoot);
        assert_eq!(ctx(&FrameBuilder::new().eva().build()), Context::Eva);
        assert_eq!(
            ctx(&FrameBuilder::new().in_game().build()),
            Context::NoCharacter
        );
    }

    #[test]
    fn pilot_by_vehicle_type() {
        let f = FrameBuilder::new().pilot(VehicleType::Spaceship).build();
        assert_eq!(
            ctx(&f),
            Context::Pilot {
                vehicle: VehicleKind::Ship
            }
        );
        let f = FrameBuilder::new().pilot(VehicleType::Ground).build();
        assert_eq!(
            ctx(&f),
            Context::Pilot {
                vehicle: VehicleKind::Ground
            }
        );
    }

    #[test]
    fn turret_wins_over_vehicle() {
        assert_eq!(ctx(&FrameBuilder::new().turret().build()), Context::Turret);
    }

    #[test]
    fn driver_seat_without_vehicle_frame_is_pilot() {
        let mut f = FrameBuilder::new().pilot(VehicleType::Ground).build();
        f.vehicle = None;
        assert_eq!(
            ctx(&f),
            Context::Pilot {
                vehicle: VehicleKind::Unknown
            }
        );
    }

    #[test]
    fn crew_seat_with_operator_mode() {
        let f = FrameBuilder::new().crew(ActorOperatorMode::Mining).build();
        let (c, sub) = classify(&f);
        assert_eq!(c, Context::Crew);
        assert_eq!(sub.operator_mode, Some("MINING"));
    }

    #[test]
    fn quantum_sub_state() {
        let f = FrameBuilder::new()
            .pilot(VehicleType::Spaceship)
            .quantum(QuantumTravelState::Traveling, 1.0, 1.0, Some((30.0, 1.0e9)))
            .build();
        let (c, sub) = classify(&f);
        assert_eq!(
            c,
            Context::Pilot {
                vehicle: VehicleKind::Ship
            }
        );
        assert_eq!(sub.quantum, Some(QuantumPhase::Traveling));
    }

    #[test]
    fn idle_in_quantum_navigation_is_aligning() {
        let mut b = FrameBuilder::new().pilot(VehicleType::Spaceship).quantum(
            QuantumTravelState::Idle,
            0.4,
            0.0,
            None,
        );
        assert_eq!(
            classify(&b.clone().build()).1.quantum,
            None,
            "flight mode, no calibration"
        );
        b = b.operator_mode(ActorOperatorMode::QuantumNavigation);
        assert_eq!(classify(&b.build()).1.quantum, Some(QuantumPhase::Aligning));
        let calibrating = FrameBuilder::new().pilot(VehicleType::Spaceship).quantum(
            QuantumTravelState::Idle,
            1.0,
            0.3,
            None,
        );
        assert_eq!(
            classify(&calibrating.build()).1.quantum,
            Some(QuantumPhase::Aligning)
        );
    }

    #[test]
    fn debounce_holds_then_switches() {
        let mut engine = ContextEngine::default();
        let t0 = Instant::now();
        let foot = FrameBuilder::new().on_foot().build();
        let eva = FrameBuilder::new().eva().build();
        let ok = ConnectionStatus::Connected;

        // From a connection state the first frame switches at once.
        assert_eq!(engine.update(&ok, Some(&foot), t0).0, Context::OnFoot);
        // A flicker shorter than the debounce does not switch.
        assert_eq!(
            engine
                .update(&ok, Some(&eva), t0 + Duration::from_millis(50))
                .0,
            Context::OnFoot
        );
        assert_eq!(
            engine
                .update(&ok, Some(&foot), t0 + Duration::from_millis(100))
                .0,
            Context::OnFoot
        );
        // A lasting change does.
        assert_eq!(
            engine
                .update(&ok, Some(&eva), t0 + Duration::from_millis(200))
                .0,
            Context::OnFoot
        );
        assert_eq!(
            engine
                .update(&ok, Some(&eva), t0 + Duration::from_millis(550))
                .0,
            Context::Eva
        );
    }

    #[test]
    fn seat_event_switches_at_once() {
        let mut engine = ContextEngine::default();
        let t0 = Instant::now();
        let ok = ConnectionStatus::Connected;
        engine.update(&ok, Some(&FrameBuilder::new().on_foot().build()), t0);
        let seated = FrameBuilder::new()
            .pilot(VehicleType::Spaceship)
            .event(GameEventType::ActorEnterSeat)
            .build();
        let (c, _) = engine.update(&ok, Some(&seated), t0 + Duration::from_millis(20));
        assert_eq!(
            c,
            Context::Pilot {
                vehicle: VehicleKind::Ship
            }
        );
    }

    #[test]
    fn connection_states_are_immediate() {
        let mut engine = ContextEngine::default();
        let t0 = Instant::now();
        let (c, _) = engine.update(&ConnectionStatus::Connecting, None, t0);
        assert_eq!(c, Context::Connecting);
        let (c, _) = engine.update(&ConnectionStatus::Unauthenticated, None, t0);
        assert_eq!(c, Context::AuthFailed);
        let (c, _) = engine.update(&ConnectionStatus::disconnected(), None, t0);
        assert_eq!(c, Context::Offline);
    }
}
