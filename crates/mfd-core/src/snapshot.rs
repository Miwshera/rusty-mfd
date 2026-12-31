//! The serialisable view of the telemetry that UI clients receive.
//!
//! - `fields`: every catalog field present in the frame, formatted by `sc-field-catalog`, so the
//!   texts match the official tools. Never format these values again in the UI.
//! - `data`: what the catalog does not cover: location hierarchy, contract, weapon list, quantum
//!   travel progress and recent events.
//! - `context` / `sub`: the debounced situation, see [`crate::context`].

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};

use sc_field_catalog::{FIELDS, FieldDef, Kind, Limits, Source, Surface, Value};
use sc_telemetry_client::{ConnectionStatus, TrackedContract};
use sc_telemetry_proto::v1::{
    QuantumTravelState, TelemetryStreamResponse, VehicleMasterMode,
    countermeasures::CountermeasureType, game_event::GameEventType,
};
use serde::Serialize;

use crate::alerts::{Alert, AlertTracker};
use crate::context::{Context, ContextEngine, QuantumPhase, SubState};
use crate::last_place::{LastPlace, PlaceMemory};

// ---------------------------------------------------------------------------------------------
// Catalog definitions

/// A catalog field definition as clients receive it once, in the `hello` message.
#[derive(Clone, Debug, Serialize)]
pub struct FieldDefDto {
    pub id: &'static str,
    pub label: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub long_label: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<&'static str>,
    /// `scalar`, `ratio01`, `gauge`, `enum`, `bool` or `count`.
    pub kind: &'static str,
    /// The sub-frame the value comes from: `vehicle`, `actor`, `weapons`, `turret`, `game`,
    /// `force_feedback`.
    pub group: &'static str,
    /// The proto path or the extractor name.
    pub source: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low: Option<LimitsDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub high: Option<LimitsDto>,
    /// The game action that toggles this field, for later touch buttons.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toggle_action: Option<&'static str>,
}

#[derive(Clone, Debug, Serialize)]
pub struct LimitsDto {
    pub warning: Option<f64>,
    pub danger: Option<f64>,
    pub critical: Option<f64>,
}

fn limits(l: &Limits) -> Option<LimitsDto> {
    (!l.is_empty()).then_some(LimitsDto {
        warning: l.warning,
        danger: l.danger,
        critical: l.critical,
    })
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Scalar => "scalar",
        Kind::Ratio01 => "ratio01",
        Kind::Gauge => "gauge",
        Kind::Enum => "enum",
        Kind::Bool => "bool",
        Kind::Count => "count",
    }
}

fn group(def: &FieldDef) -> &'static str {
    match def.source {
        Source::Path(p) => match p.split('.').next().unwrap_or("") {
            "vehicle" => "vehicle",
            "actor" => "actor",
            "weapons" => "weapons",
            "turret" => "turret",
            "game" => "game",
            "force_feedback" => "force_feedback",
            _ => "other",
        },
        Source::Extract(e) => {
            if e.starts_with("ShieldFace") || e.starts_with("AllPower") {
                "vehicle"
            } else if e.starts_with("Location") {
                "actor"
            } else if e.starts_with("Countermeasure")
                || e.starts_with("ReadyWeapon")
                || e.starts_with("TotalWeapon")
                || e.starts_with("ActivePreset")
            {
                "weapons"
            } else if e.contains("turret") {
                "turret"
            } else {
                "other"
            }
        }
    }
}

/// All catalog definitions, in catalog order.
#[must_use]
pub fn field_defs() -> Vec<FieldDefDto> {
    FIELDS
        .iter()
        .map(|def| FieldDefDto {
            id: def.id,
            label: def.label,
            long_label: def.long_label,
            unit: def.unit,
            kind: kind_name(def.kind),
            group: group(def),
            source: match def.source {
                Source::Path(p) | Source::Extract(p) => p,
            },
            low: limits(&def.low),
            high: limits(&def.high),
            toggle_action: match def.access {
                sc_field_catalog::Access::Toggle { action, .. } => Some(action),
                _ => None,
            },
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Field readings

/// One catalog field in one frame.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Reading {
    /// The catalog text with its unit, such as `1,250 m` or `ON`.
    pub text: String,
    /// The number in display units (after the catalog transform). `None` for text, enums, bools
    /// and sentinels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// The maximum of a gauge, in display units.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    /// Bool and availability fields: on or off. Availability that is not installed reads `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
    /// `warning`, `danger` or `critical` when the value is past a catalog limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<&'static str>,
    /// The enum member name, such as `DEPLOYED` or `TRAVELING`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<&'static str>,
}

/// The number as the catalog shows it, or `None` where it shows a sentinel instead.
fn display_number(def: &FieldDef, raw: f64) -> Option<f64> {
    if !raw.is_finite() || (raw == 0.0 && def.zero_sentinel.is_some()) {
        return None;
    }
    if def
        .sentinel
        .is_some_and(|s| s.abs_ge.is_some_and(|limit| raw.abs() >= limit))
    {
        return None;
    }
    Some(def.transform.map_or(raw, |t| raw * t.multiply))
}

/// `low` trips at or below a limit, `high` at or above; the worst level wins.
fn level(def: &FieldDef, value: f64) -> Option<&'static str> {
    let past = |pick: fn(&Limits) -> Option<f64>| {
        pick(&def.low).is_some_and(|l| value <= l) || pick(&def.high).is_some_and(|l| value >= l)
    };
    if past(|l| l.critical) {
        Some("critical")
    } else if past(|l| l.danger) {
        Some("danger")
    } else if past(|l| l.warning) {
        Some("warning")
    } else {
        None
    }
}

#[allow(clippy::cast_precision_loss)]
fn reading(def: &FieldDef, value: Value<'_>) -> Reading {
    let text = sc_field_catalog::format(def, value, Surface::Title);
    let (number, max, on, state) = match value {
        Value::F32(v) => (display_number(def, f64::from(v)), None, None, None),
        Value::I32(v) => (display_number(def, f64::from(v)), None, None, None),
        Value::U32(v) => (display_number(def, f64::from(v)), None, None, None),
        Value::I64(v) => (display_number(def, v as f64), None, None, None),
        Value::Gauge { current, max } => (
            display_number(def, f64::from(current)),
            display_number(def, f64::from(max)),
            None,
            None,
        ),
        Value::Bool(v) => (None, None, Some(v), None),
        Value::Availability { enabled, active } => (None, None, enabled.then_some(active), None),
        Value::Enum { name, .. } => (None, None, None, name),
        Value::Str(_) => (None, None, None, None),
    };
    Reading {
        level: number.and_then(|n| level(def, n)),
        text,
        value: number,
        max,
        on,
        state,
    }
}

/// Every catalog field that the frame has data for.
#[must_use]
pub fn readings(frame: &TelemetryStreamResponse) -> BTreeMap<&'static str, Reading> {
    let mut readings: BTreeMap<_, _> = FIELDS
        .iter()
        .filter_map(|def| {
            let mut r = reading(def, def.read(frame)?);
            if AS_PERCENT.contains(&def.id) {
                as_percent(&mut r);
            }
            if VITALS.contains(&def.id) {
                vital_as_percent(&mut r);
            }
            if def.id.starts_with("ifcs_") {
                not_installed_as_off(&mut r);
            }
            if def.id == "ifcs_coupled" {
                as_decoupled(&mut r);
            }
            Some((def.id, r))
        })
        .collect();
    without_unknown_fuel(&mut readings);
    readings
}

/// With the engines off the game sends no quantum fuel, but 0 hydrogen, whatever is in the tank
/// (seen 2026-12-25 in an Anvil Paladin). That 0 is no reading: "—" instead of an empty tank.
fn without_unknown_fuel(readings: &mut BTreeMap<&'static str, Reading>) {
    let engines_off = readings
        .get("pwr_engines")
        .is_some_and(|r| r.on == Some(false));
    let zero = readings
        .get("h2_fuel")
        .is_some_and(|r| r.value == Some(0.0));
    if engines_off && zero {
        readings.remove("h2_fuel");
    }
}

/// Ratios the catalog writes as 0..1 ("0.92") while hydrogen and quantum fuel beside them read in
/// percent: these read "92%" too. The value stays the ratio, so bars fill alike.
const AS_PERCENT: [&str; 2] = ["boost_reserves", "boost_output"];

fn as_percent(r: &mut Reading) {
    if let Some(v) = r.value {
        r.text = format!("{:.0}%", v * 100.0);
    }
}

/// Vitals the game counts from 0 to 100 and the catalog writes without a unit ("100.0"), while
/// oxygen beside them reads in percent.
const VITALS: [&str; 3] = ["health", "hunger", "thirst"];

/// An injury lowers the maximum (seen 2026-12-21: 95.2 of 95.2). The percentage and the bar stay
/// on the full 100, so what is missing shows. Below 1 it still reads "1%": 0 means dead.
fn vital_as_percent(r: &mut Reading) {
    if let Some(v) = r.value {
        r.text = format!("{:.0}%", if v > 0.0 { v.max(1.0) } else { 0.0 });
        r.max = Some(100.0);
    }
}

/// The flight settings are switched off as `enabled: false, active: false`, which the catalog
/// renders as "not installed" (seen 2026-12-22 in an Anvil Arrow: the speed limiter toggles
/// ON ↔ N/I, so does coupled flight). An IFCS setting that reads N/I is off.
fn not_installed_as_off(r: &mut Reading) {
    if r.text == "N/I" && r.on.is_none() && r.state.is_none() && r.value.is_none() {
        r.on = Some(false);
        r.text = "OFF".to_owned();
    }
}

/// `ifcs_coupled` is labelled DECOUPLE (its action toggles decoupling), so the lamp is lit while
/// the ship flies decoupled: the game's "coupled" inverted.
fn as_decoupled(r: &mut Reading) {
    if r.state.is_some() || r.value.is_some() {
        return;
    }
    let decoupled = r.on != Some(true);
    r.on = Some(decoupled);
    r.text = if decoupled { "ON" } else { "OFF" }.to_owned();
}

// ---------------------------------------------------------------------------------------------
// Extra data

#[derive(Clone, Debug, Default, Serialize)]
pub struct Data {
    /// Which sub-frames the current frame carries.
    pub present: Present,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantum: Option<QuantumData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vehicle: Option<VehicleData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor: Option<ActorData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weapons: Option<WeaponsData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract: Option<ContractData>,
    /// The newest game events first, at most [`EVENT_HISTORY`].
    pub events: Vec<EventData>,
    /// The game session: mode, menu, and the debug statistics the catalog has no field for.
    pub game: GameData,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct GameData {
    /// The game's mode id, such as `SC_Default` or `SC_Frontend`; empty when unknown.
    pub game_mode: String,
    pub menu_open: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debug: Option<DebugData>,
}

/// Debug statistics beyond the catalog's (fps, frame and thread times, VRAM in use, ping,
/// packet loss, server fps). Sent while the game's debug display info is on.
#[derive(Clone, Debug, Default, Serialize)]
pub struct DebugData {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vram_budget_mb: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_in_bps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_out_bps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server_min_frame_ms: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server_max_frame_ms: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server_hitches: Option<u32>,
    pub universe_time_ms: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shard_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shard_name: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct Present {
    pub vehicle: bool,
    pub actor: bool,
    pub weapons: bool,
    pub turret: bool,
    pub force_feedback: bool,
    pub debug: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct QuantumData {
    /// The game's state: `OFF`, `IDLE`, `ALIGNING`, `TRAVELING` or `COOLDOWN`.
    pub state: &'static str,
    /// What the UI shows: `aligning` (spool and calibration), `traveling`, `cooldown`, or `null`
    /// when the drive is idle or off. See `context::quantum_phase`.
    pub phase: Option<QuantumPhase>,
    pub spool: f32,
    pub calibration: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta_s: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining_m: Option<f64>,
    /// The longest remaining distance seen in this jump: the length of the jump.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_m: Option<f64>,
    /// Travel progress from 0 to 1, from `remaining_m` relative to `total_m`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct VehicleData {
    pub name: String,
    pub manufacturer: String,
    pub class_name: String,
    /// Shield faces in game order: front, back, left, right. 1, 2 or 4 entries.
    pub shield_faces: Vec<f32>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ActorData {
    pub player_name: String,
    /// Outermost first: system, planet, moon, local location.
    pub location: Vec<String>,
    /// The last exact place, while the game only names the star system (aboard ships).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_place: Option<LastPlace>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jurisdiction: Option<String>,
    pub armistice_zone: bool,
    pub seat_name: String,
    /// The seat name made readable, when it follows the game's naming scheme.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seat: Option<crate::seat::SeatLabel>,
}

#[derive(Clone, Debug, Serialize)]
pub struct WeaponsData {
    pub preset_index: u32,
    pub preset_name: String,
    /// As the game sends them, with entity names.
    pub weapons: Vec<WeaponData>,
    pub groups: Vec<WeaponGroup>,
    pub countermeasures: Vec<CountermeasureData>,
    /// Weapons converge at a fallback distance while no target is locked.
    pub fallback_convergence: bool,
}

/// Identical weapons together, in the order the game lists them: "5× Laser Repeater, 3 ready".
#[derive(Clone, Debug, Serialize)]
pub struct WeaponGroup {
    /// Readable name, see `names::weapon`.
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u8>,
    pub count: u32,
    pub ready: u32,
    pub powered: u32,
    pub in_preset: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct WeaponData {
    pub name: String,
    pub powered: bool,
    pub ready: bool,
    pub in_preset: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct CountermeasureData {
    /// `DECOY` or `NOISE`.
    pub kind: &'static str,
    pub amount: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct ContractData {
    pub title: String,
    pub giver: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub objective: Option<String>,
    pub completed: u32,
    pub total: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_at_unix_ms: Option<i64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct EventData {
    /// `ACTOR_SPAWN`, `ACTOR_DEAD`, `ACTOR_ENTER_SEAT`, ...
    pub kind: &'static str,
    pub sequence: u64,
    pub game_time_ms: i64,
}

pub const EVENT_HISTORY: usize = 20;

fn event_name(raw: i32) -> &'static str {
    match GameEventType::try_from(raw) {
        Ok(GameEventType::ActorSpawn) => "ACTOR_SPAWN",
        Ok(GameEventType::ActorDead) => "ACTOR_DEAD",
        Ok(GameEventType::ActorEnterSeat) => "ACTOR_ENTER_SEAT",
        Ok(GameEventType::ActorLeaveSeat) => "ACTOR_LEAVE_SEAT",
        Ok(GameEventType::ActorRespawn) => "ACTOR_RESPAWN",
        Ok(GameEventType::ActorDowned) => "ACTOR_DOWNED",
        Ok(GameEventType::Unspecified) => "UNSPECIFIED",
        Err(_) => "UNKNOWN",
    }
}

fn qt_state_name(raw: i32) -> &'static str {
    match QuantumTravelState::try_from(raw) {
        Ok(QuantumTravelState::Off) => "OFF",
        Ok(QuantumTravelState::Idle) => "IDLE",
        Ok(QuantumTravelState::Aligning) => "ALIGNING",
        Ok(QuantumTravelState::Traveling) => "TRAVELING",
        Ok(QuantumTravelState::Cooldown) => "COOLDOWN",
        _ => "UNKNOWN",
    }
}

// ---------------------------------------------------------------------------------------------
// Snapshot

#[derive(Clone, Debug, Serialize)]
pub struct StatusDto {
    /// `offline`, `connecting`, `connected` or `auth_failed`.
    pub state: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl From<&ConnectionStatus> for StatusDto {
    fn from(status: &ConnectionStatus) -> Self {
        match status {
            ConnectionStatus::Disconnected { last_error } => Self {
                state: "offline",
                error: last_error.clone(),
            },
            ConnectionStatus::Connecting => Self {
                state: "connecting",
                error: None,
            },
            ConnectionStatus::Connected | ConnectionStatus::Stale => Self {
                state: "connected",
                error: None,
            },
            ConnectionStatus::Unauthenticated => Self {
                state: "auth_failed",
                error: Some(sc_telemetry_client::PASSPHRASE_HINT.to_owned()),
            },
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Snapshot {
    /// The frame's sequence number, 0 without a frame.
    pub seq: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_time_ms: Option<i64>,
    pub status: StatusDto,
    pub context: Context,
    pub sub: SubState,
    pub fields: BTreeMap<&'static str, Reading>,
    pub data: Data,
    /// What the player must know now, most urgent first. See [`crate::alerts`].
    pub alerts: Vec<Alert>,
}

impl Snapshot {
    #[must_use]
    pub fn empty(status: &ConnectionStatus) -> Self {
        Self {
            seq: 0,
            game_time_ms: None,
            status: status.into(),
            context: crate::context::from_status(status).unwrap_or(Context::Connecting),
            sub: SubState::default(),
            fields: BTreeMap::new(),
            data: Data::default(),
            alerts: Vec::new(),
        }
    }

    /// The snapshot in other display units. See [`crate::units`].
    #[must_use]
    pub fn with_units(&self, units: crate::units::Units) -> Self {
        let mut copy = self.clone();
        units.apply(&mut copy.fields);
        copy
    }

    /// Only the named fields; for small clients that ask for a few values.
    #[must_use]
    pub fn filtered(&self, ids: &[String]) -> Self {
        let mut copy = self.clone();
        copy.fields
            .retain(|id, _| ids.iter().any(|want| want == id));
        copy
    }
}

/// Turns frames into snapshots. It keeps what spans frames: the debounced context, the length of
/// the current quantum jump and the recent events.
#[derive(Debug, Default)]
pub struct Snapshotter {
    engine: ContextEngine,
    jump_total_m: Option<f64>,
    last_quantum: Option<QuantumPhase>,
    /// Set when a jump ends, until the drive has spooled up again.
    cooldown: Option<Cooldown>,
    alerts: AlertTracker,
    events: VecDeque<EventData>,
    last_seq: u64,
    /// The last shard name the game sent, with its shard id: the game sends the id in every
    /// debug frame but the name only now and then.
    shard_name: Option<(String, String)>,
    places: PlaceMemory,
}

impl Snapshotter {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn build(
        &mut self,
        status: &ConnectionStatus,
        frame: Option<&TelemetryStreamResponse>,
        contract: Option<&TrackedContract>,
        now: Instant,
    ) -> Snapshot {
        let connected = matches!(
            status,
            ConnectionStatus::Connected | ConnectionStatus::Stale
        );
        let frame = frame.filter(|_| connected);
        let (context, mut sub) = self.engine.update(status, frame, now);
        let alerts = self.alerts.update(frame, context, now);
        let Some(frame) = frame else {
            self.jump_total_m = None;
            let mut snap = Snapshot::empty(status);
            snap.context = context;
            snap.data.events = self.events.iter().cloned().collect();
            return snap;
        };

        let header = frame.header.unwrap_or_default();
        // The game resends a frame with the same sequence; count its events once.
        if header.sequence != self.last_seq {
            self.last_seq = header.sequence;
            if let Some(events) = &frame.events {
                for ev in &events.events {
                    self.events.push_front(EventData {
                        kind: event_name(ev.r#type),
                        sequence: header.sequence,
                        game_time_ms: header.game_time_unix_ms,
                    });
                }
                self.events.truncate(EVENT_HISTORY);
            }
        }

        let last_place = self.places.update(frame, now);
        let data = Data {
            present: Present {
                vehicle: frame.vehicle.is_some(),
                actor: frame.actor.is_some(),
                weapons: frame.weapons.is_some(),
                turret: frame.turret.is_some(),
                force_feedback: frame.force_feedback.is_some(),
                debug: frame.game.as_ref().is_some_and(|g| g.debug.is_some()),
            },
            quantum: self.quantum(frame, &mut sub, now),
            vehicle: vehicle_data(frame),
            actor: actor_data(frame).map(|a| ActorData { last_place, ..a }),
            weapons: weapons_data(frame),
            contract: contract.and_then(contract_data),
            events: self.events.iter().cloned().collect(),
            game: self.game_data(frame),
        };

        Snapshot {
            seq: header.sequence,
            game_time_ms: Some(header.game_time_unix_ms),
            status: status.into(),
            context,
            sub,
            fields: readings(frame),
            data,
            alerts,
        }
    }

    fn quantum(
        &mut self,
        frame: &TelemetryStreamResponse,
        sub: &mut SubState,
        now: Instant,
    ) -> Option<QuantumData> {
        let vehicle = frame.vehicle.as_ref()?.state.as_ref()?;
        let qt = vehicle.quantum_travel.as_ref()?;
        let combat = vehicle.master_mode.as_ref().is_some_and(|m| {
            matches!(
                VehicleMasterMode::try_from(m.mode),
                Ok(VehicleMasterMode::Scm | VehicleMasterMode::Stealth)
            )
        });
        sub.quantum = if combat && sub.quantum != Some(QuantumPhase::Traveling) {
            // The drive works in navigation mode only and does not spool up here, so a cooldown
            // would not see its end.
            self.cooldown = None;
            None
        } else {
            self.refine_phase(sub.quantum, qt.spool_ratio, now)
        };
        let traveling = sub.quantum == Some(QuantumPhase::Traveling);
        if traveling && self.last_quantum != Some(QuantumPhase::Traveling) {
            // A new jump; an aborted one must not leave its length behind.
            self.jump_total_m = None;
        }
        self.last_quantum = sub.quantum;
        if traveling {
            if let Some(remaining) = qt
                .remaining_distance_m
                .filter(|r| r.is_finite() && *r >= 0.0)
            {
                let total = self.jump_total_m.map_or(remaining, |t| t.max(remaining));
                self.jump_total_m = Some(total);
            }
        } else {
            self.jump_total_m = None;
        }
        let progress = match (qt.remaining_distance_m, self.jump_total_m) {
            (Some(rem), Some(total)) if total > 0.0 => Some((1.0 - rem / total).clamp(0.0, 1.0)),
            _ => None,
        };
        Some(QuantumData {
            state: qt_state_name(qt.state),
            phase: sub.quantum,
            spool: qt.spool_ratio,
            calibration: qt.calibration_ratio,
            destination: qt.destination.as_ref().map(|d| d.display_name.clone()),
            eta_s: qt.eta_seconds,
            remaining_m: qt.remaining_distance_m,
            total_m: self.jump_total_m,
            progress,
        })
    }
}

impl Snapshotter {
    /// The game shows a cooldown after every jump, but its `COOLDOWN` state often lasts only a
    /// frame or two; the drive then spools up again in `IDLE`. So a jump's end starts the
    /// cooldown, and it lasts until the spool has dropped and come back to full.
    fn refine_phase(
        &mut self,
        raw: Option<QuantumPhase>,
        spool: f32,
        now: Instant,
    ) -> Option<QuantumPhase> {
        if raw == Some(QuantumPhase::Traveling) {
            self.cooldown = None;
            return raw;
        }
        if self.last_quantum == Some(QuantumPhase::Traveling) || raw == Some(QuantumPhase::Cooldown)
        {
            self.cooldown.get_or_insert(Cooldown {
                since: now,
                spool_dropped: false,
            });
        }
        if let Some(c) = &mut self.cooldown {
            // `COOLDOWN` begins with an empty spool; whoever joins later may find it full again.
            c.spool_dropped |= spool < 1.0 || raw == Some(QuantumPhase::Cooldown);
            let done = (c.spool_dropped && spool >= 1.0 && raw != Some(QuantumPhase::Cooldown))
                || now.duration_since(c.since) > COOLDOWN_LIMIT;
            if done {
                self.cooldown = None;
            } else {
                return Some(QuantumPhase::Cooldown);
            }
        }
        raw
    }
}

#[derive(Debug)]
struct Cooldown {
    since: Instant,
    spool_dropped: bool,
}

/// A cooldown that never sees the spool come back (drive switched off) ends after this.
const COOLDOWN_LIMIT: Duration = Duration::from_secs(60);

fn vehicle_data(frame: &TelemetryStreamResponse) -> Option<VehicleData> {
    let v = frame.vehicle.as_ref()?.state.as_ref()?;
    Some(VehicleData {
        name: v.name.clone(),
        manufacturer: v.manufacturer.clone(),
        class_name: v.class_name.clone(),
        shield_faces: v
            .shields
            .as_ref()
            .map(|s| s.faces.clone())
            .unwrap_or_default(),
    })
}

fn actor_data(frame: &TelemetryStreamResponse) -> Option<ActorData> {
    let s = frame.actor.as_ref()?.state.as_ref()?;
    let loc = s.location.as_ref();
    Some(ActorData {
        player_name: s.player_name.clone(),
        location: loc
            .map(|l| l.hierarchy.iter().map(|n| n.display_name.clone()).collect())
            .unwrap_or_default(),
        last_place: None,
        jurisdiction: loc
            .and_then(|l| l.jurisdiction.as_ref())
            .map(|j| j.display_name.clone()),
        armistice_zone: loc.is_some_and(|l| l.armistice_zone),
        seat_name: s.seat_name.clone(),
        seat: crate::seat::parse(&s.seat_name),
    })
}

impl Snapshotter {
    /// The game data, with the shard name kept while the shard stays the same.
    fn game_data(&mut self, frame: &TelemetryStreamResponse) -> GameData {
        let mut data = game_data(frame);
        if let Some(debug) = data.debug.as_mut() {
            match (&debug.shard_id, &debug.shard_name) {
                (Some(id), Some(name)) => self.shard_name = Some((id.clone(), name.clone())),
                (Some(id), None) => {
                    debug.shard_name = self
                        .shard_name
                        .as_ref()
                        .filter(|(known, _)| known == id)
                        .map(|(_, name)| name.clone());
                }
                (None, _) => {}
            }
        }
        data
    }
}

fn game_data(frame: &TelemetryStreamResponse) -> GameData {
    let Some(game) = &frame.game else {
        return GameData::default();
    };
    GameData {
        game_mode: game.game_mode.clone(),
        menu_open: game.menu_open,
        debug: game.debug.as_ref().map(|d| DebugData {
            vram_budget_mb: d.vram.map(|v| v.budget_mb),
            net_in_bps: d.network.map(|n| n.bits_per_second_in),
            net_out_bps: d.network.map(|n| n.bits_per_second_out),
            server_min_frame_ms: d.server.map(|s| s.min_frame_time_ms),
            server_max_frame_ms: d.server.map(|s| s.max_frame_time_ms),
            server_hitches: d.server.map(|s| s.hitch_count),
            universe_time_ms: d.universe_time_unix_ms,
            shard_id: d.shard_id.clone(),
            shard_name: d.shard_name.clone(),
        }),
    }
}

fn weapons_data(frame: &TelemetryStreamResponse) -> Option<WeaponsData> {
    let w = frame.weapons.as_ref()?;
    let mut groups: Vec<WeaponGroup> = Vec::new();
    for x in &w.weapons {
        let readable = crate::names::weapon(&x.name);
        let i = groups
            .iter()
            .position(|g| g.name == readable.name && g.size == readable.size)
            .unwrap_or_else(|| {
                groups.push(WeaponGroup {
                    name: readable.name,
                    size: readable.size,
                    count: 0,
                    ready: 0,
                    powered: 0,
                    in_preset: 0,
                });
                groups.len() - 1
            });
        let g = &mut groups[i];
        g.count += 1;
        g.ready += u32::from(x.ready_to_fire);
        g.powered += u32::from(x.is_powered);
        g.in_preset += u32::from(x.contained_in_preset);
    }
    Some(WeaponsData {
        groups,
        fallback_convergence: w
            .settings
            .as_ref()
            .is_some_and(|s| s.fallback_convergence_distance),
        preset_index: w.preset_index,
        preset_name: w.preset_name.clone(),
        weapons: w
            .weapons
            .iter()
            .map(|x| WeaponData {
                name: x.name.clone(),
                powered: x.is_powered,
                ready: x.ready_to_fire,
                in_preset: x.contained_in_preset,
            })
            .collect(),
        countermeasures: w
            .countermeasures
            .iter()
            .map(|c| CountermeasureData {
                kind: match CountermeasureType::try_from(c.r#type) {
                    Ok(CountermeasureType::Decoy) => "DECOY",
                    Ok(CountermeasureType::Noise) => "NOISE",
                    _ => "UNKNOWN",
                },
                amount: c.amount,
            })
            .collect(),
    })
}

/// A game text without the format placeholders the game sometimes leaves unfilled
/// ("Waves Defeated: %ls" becomes "Waves Defeated"), and without what they leave dangling.
fn game_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        // printf style: %[flags][width][.precision][length]conversion
        let mut spec = String::from('%');
        while let Some(&n) = chars.peek() {
            if n.is_ascii_digit() || matches!(n, '.' | '-' | '+' | 'l' | 'h') {
                spec.push(n);
                chars.next();
            } else {
                break;
            }
        }
        match chars.peek() {
            Some('s' | 'S' | 'd' | 'i' | 'u' | 'f' | 'g' | 'x') => {
                chars.next();
            }
            Some('%') => {
                chars.next();
                out.push('%');
            }
            _ => out.push_str(&spec),
        }
    }
    out.trim_end_matches(|c: char| c.is_whitespace() || c == ':')
        .trim()
        .to_string()
}

fn contract_data(tracked: &TrackedContract) -> Option<ContractData> {
    let d: &Arc<_> = tracked.details.as_ref()?;
    Some(ContractData {
        title: game_text(&d.title),
        giver: game_text(&d.giver_name),
        objective: d
            .current_objective
            .as_ref()
            .map(|o| game_text(&o.text))
            .filter(|t| !t.is_empty()),
        completed: d.objectives_completed,
        total: d.objectives_total,
        ends_at_unix_ms: d.ends_at_unix_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock_scenarios::FrameBuilder;
    use sc_telemetry_proto::v1::{ActorOperatorMode, QuantumTravelState, VehicleType};

    #[test]
    fn game_texts_lose_unfilled_placeholders() {
        assert_eq!(game_text("Waves Defeated: %ls"), "Waves Defeated");
        assert_eq!(game_text("Deliver %d/%d boxes to %s"), "Deliver / boxes to");
        assert_eq!(
            game_text("Total Criminals Neutralized: 0"),
            "Total Criminals Neutralized: 0"
        );
        assert_eq!(game_text("100% done"), "100% done");
        assert_eq!(game_text("%ls"), "");
    }

    #[test]
    fn every_def_has_a_known_group() {
        for def in field_defs() {
            assert_ne!(
                def.group, "other",
                "{} ({}) has no group",
                def.id, def.source
            );
        }
    }

    #[test]
    fn boost_reads_in_percent() {
        let mut r = Reading {
            text: "0.92".into(),
            value: Some(0.92),
            max: None,
            level: None,
            on: None,
            state: None,
        };
        as_percent(&mut r);
        assert_eq!((r.text.as_str(), r.value), ("92%", Some(0.92)));
    }

    #[test]
    fn vitals_read_in_percent_of_the_full_hundred() {
        let health = |current: f32, max: f32| {
            let mut frame = FrameBuilder::new().on_foot().build();
            let actor = frame.actor.as_mut().unwrap();
            let gauge = actor.vitals.as_mut().unwrap().health.as_mut().unwrap();
            (gauge.current, gauge.max) = (current, max);
            let r = &readings(&frame)["health"];
            (r.text.clone(), r.max, r.level)
        };
        let full = Some(100.0);
        assert_eq!(health(100.0, 100.0), ("100%".into(), full, None));
        assert_eq!(health(99.69, 100.0), ("100%".into(), full, None));
        assert_eq!(health(95.16, 95.16), ("95%".into(), full, None));
        // Close to death is not dead.
        assert_eq!(health(0.3, 100.0), ("1%".into(), full, Some("critical")));
        assert_eq!(health(0.0, 100.0), ("0%".into(), full, Some("critical")));

        let all = readings(&FrameBuilder::new().on_foot().build());
        assert_eq!((&*all["hunger"].text, &*all["thirst"].text), ("61%", "44%"));
    }

    #[test]
    fn hydrogen_is_unknown_while_the_engines_are_off() {
        let hydrogen = |engines: bool, level: f32| {
            let mut frame = FrameBuilder::new().pilot(VehicleType::Spaceship).build();
            let state = frame.vehicle.as_mut().unwrap().state.as_mut().unwrap();
            state.power.as_mut().unwrap().engines = engines;
            let flight = state.flight.as_mut().unwrap();
            flight.instruments.as_mut().unwrap().hydrogen_fuel = level;
            readings(&frame).get("h2_fuel").map(|r| r.text.clone())
        };
        assert_eq!(hydrogen(false, 0.0), None);
        // A level that the game does send counts, and so does a tank that is really empty.
        assert_eq!(hydrogen(false, 0.5).as_deref(), Some("50%"));
        assert_eq!(hydrogen(true, 0.0).as_deref(), Some("0%"));
    }

    #[test]
    fn the_decouple_lamp_is_lit_while_decoupled() {
        let reading = |text: &str, on: Option<bool>| Reading {
            text: text.into(),
            value: None,
            max: None,
            level: None,
            on,
            state: None,
        };
        // Coupled: the game's ON, the lamp off.
        let mut r = reading("ON", Some(true));
        as_decoupled(&mut r);
        assert_eq!((r.text.as_str(), r.on), ("OFF", Some(false)));
        // Decoupled: the game says "not installed"; the lamp is lit.
        let mut r = reading("N/I", None);
        not_installed_as_off(&mut r);
        as_decoupled(&mut r);
        assert_eq!((r.text.as_str(), r.on), ("ON", Some(true)));
    }

    #[test]
    fn empty_frame_has_no_fields() {
        assert!(readings(&TelemetryStreamResponse::default()).is_empty());
    }

    #[test]
    fn the_shard_name_stays_while_the_shard_does() {
        // The game sends the shard id in every debug frame, the name only now and then.
        let frame = |seq: u64, id: &str, name: Option<&str>| {
            let mut f = FrameBuilder::new()
                .header(seq, 1000)
                .debug_stats(seq)
                .build();
            let d = f.game.as_mut().unwrap().debug.as_mut().unwrap();
            d.shard_id = Some(id.into());
            d.shard_name = name.map(Into::into);
            f
        };
        let mut s = Snapshotter::new();
        let mut name = |f: TelemetryStreamResponse| {
            let snap = s.build(&ConnectionStatus::Connected, Some(&f), None, Instant::now());
            snap.data.game.debug.unwrap().shard_name
        };
        assert_eq!(name(frame(1, "pub_a_1", None)), None);
        assert_eq!(
            name(frame(2, "pub_a_1", Some("punctual_landing"))).as_deref(),
            Some("punctual_landing")
        );
        assert_eq!(
            name(frame(3, "pub_a_1", None)).as_deref(),
            Some("punctual_landing")
        );
        // Another shard: the old name no longer applies.
        assert_eq!(name(frame(4, "pub_b_2", None)), None);
    }

    #[test]
    fn pilot_frame_reads_and_serialises() {
        let frame = FrameBuilder::new()
            .header(7, 1000)
            .pilot(VehicleType::Spaceship)
            .flight(120.0, Some(5000.0), 90.0)
            .build();
        let mut s = Snapshotter::new();
        let snap = s.build(
            &ConnectionStatus::Connected,
            Some(&frame),
            None,
            Instant::now(),
        );
        assert_eq!(snap.seq, 7);
        assert_eq!(snap.fields["pwr_shields"].on, Some(true));
        assert!(snap.fields["speed"].value.is_some());
        assert_eq!(snap.fields["veh_name"].text, "Drake Cutlass Black");
        assert_eq!(snap.data.vehicle.as_ref().unwrap().shield_faces.len(), 2);
        let json = serde_json::to_value(&snap).unwrap();
        assert_eq!(json["context"]["kind"], "pilot");
        assert_eq!(json["context"]["vehicle"], "ship");
        assert_eq!(json["status"]["state"], "connected");
    }

    #[test]
    fn quantum_progress_tracks_the_jump() {
        let mut s = Snapshotter::new();
        let now = Instant::now();
        let ok = ConnectionStatus::Connected;
        let at = |rem: f64| {
            FrameBuilder::new()
                .pilot(VehicleType::Spaceship)
                .quantum(QuantumTravelState::Traveling, 1.0, 1.0, Some((10.0, rem)))
                .build()
        };
        let q = s
            .build(&ok, Some(&at(1000.0)), None, now)
            .data
            .quantum
            .unwrap();
        assert_eq!(q.progress, Some(0.0));
        let q = s
            .build(&ok, Some(&at(250.0)), None, now)
            .data
            .quantum
            .unwrap();
        assert_eq!(q.total_m, Some(1000.0));
        assert_eq!(q.progress, Some(0.75));
        assert_eq!(q.destination.as_deref(), Some("ArcCorp"));
        // Idle resets the jump.
        let idle = FrameBuilder::new()
            .pilot(VehicleType::Spaceship)
            .quantum(QuantumTravelState::Idle, 0.0, 0.0, None)
            .build();
        let q = s.build(&ok, Some(&idle), None, now).data.quantum.unwrap();
        assert_eq!((q.total_m, q.progress), (None, None));
        // The next jump measures its own length, even if shorter.
        s.build(&ok, Some(&at(100.0)), None, now);
        let q = s
            .build(&ok, Some(&at(50.0)), None, now)
            .data
            .quantum
            .unwrap();
        assert_eq!((q.total_m, q.progress), (Some(100.0), Some(0.5)));
    }

    #[test]
    fn cooldown_lasts_until_the_drive_has_spooled_up() {
        let mut s = Snapshotter::new();
        let t0 = Instant::now();
        let ok = ConnectionStatus::Connected;
        let ms = |n: u64| t0 + Duration::from_millis(n);
        let qt = |state, spool: f32, travel| {
            FrameBuilder::new()
                .pilot(VehicleType::Spaceship)
                .operator_mode(ActorOperatorMode::QuantumNavigation)
                .quantum(state, spool, 1.0, travel)
                .build()
        };
        let quantum =
            |s: &mut Snapshotter, f, at| s.build(&ok, Some(&f), None, at).data.quantum.unwrap();

        quantum(
            &mut s,
            qt(QuantumTravelState::Traveling, 1.0, Some((5.0, 5.0e6))),
            ms(0),
        );

        // Arrival: IDLE at full spool, a short COOLDOWN, then IDLE spooling up again.
        let q = quantum(&mut s, qt(QuantumTravelState::Idle, 1.0, None), ms(3000));
        assert_eq!(q.phase, Some(QuantumPhase::Cooldown));
        quantum(
            &mut s,
            qt(QuantumTravelState::Cooldown, 0.0, None),
            ms(3100),
        );
        let q = quantum(&mut s, qt(QuantumTravelState::Idle, 0.5, None), ms(6000));
        assert_eq!(q.phase, Some(QuantumPhase::Cooldown));
        // Sometimes the game keeps COOLDOWN going, even seconds after the spool is full.
        let q = quantum(
            &mut s,
            qt(QuantumTravelState::Cooldown, 1.0, None),
            ms(8000),
        );
        assert_eq!(q.phase, Some(QuantumPhase::Cooldown));
        let snap = s.build(
            &ok,
            Some(&qt(QuantumTravelState::Idle, 1.0, None)),
            None,
            ms(9000),
        );
        assert_eq!(snap.sub.quantum, Some(QuantumPhase::Aligning));
    }

    #[test]
    fn a_cooldown_joined_late_ends_with_the_game_s() {
        let mut s = Snapshotter::new();
        let now = Instant::now();
        let mut phase = |state| {
            let f = FrameBuilder::new()
                .pilot(VehicleType::Spaceship)
                .operator_mode(ActorOperatorMode::QuantumNavigation)
                .quantum(state, 1.0, 1.0, None)
                .build();
            s.build(&ConnectionStatus::Connected, Some(&f), None, now)
                .sub
                .quantum
        };
        assert_eq!(
            phase(QuantumTravelState::Cooldown),
            Some(QuantumPhase::Cooldown)
        );
        assert_eq!(
            phase(QuantumTravelState::Idle),
            Some(QuantumPhase::Aligning)
        );
    }

    #[test]
    fn leaving_navigation_mode_ends_the_cooldown() {
        let mut s = Snapshotter::new();
        let t0 = Instant::now();
        let mut phase = |state, mode: VehicleMasterMode, seat, secs| {
            let mut f = FrameBuilder::new()
                .pilot(VehicleType::Spaceship)
                .operator_mode(seat)
                .quantum(state, 0.0, 0.5, None)
                .build();
            let vehicle = f.vehicle.as_mut().unwrap().state.as_mut().unwrap();
            vehicle.master_mode.as_mut().unwrap().mode = mode as i32;
            let now = t0 + Duration::from_secs(secs);
            s.build(&ConnectionStatus::Connected, Some(&f), None, now)
                .sub
                .quantum
        };
        let (nav, scm) = (VehicleMasterMode::Navigation, VehicleMasterMode::Scm);
        let (qt, guns) = (
            ActorOperatorMode::QuantumNavigation,
            ActorOperatorMode::Combat,
        );
        use QuantumTravelState::{Cooldown, Idle, Traveling};

        // A jump broken off, then into combat: no quantum view, whatever the drive still reports.
        assert_eq!(phase(Traveling, nav, qt, 0), Some(QuantumPhase::Traveling));
        assert_eq!(phase(Idle, nav, qt, 1), Some(QuantumPhase::Cooldown));
        assert_eq!(phase(Cooldown, scm, guns, 2), None);
        assert_eq!(phase(Idle, scm, guns, 3), None);
        // Back in navigation mode the drive spools up; the old cooldown does not return.
        assert_eq!(phase(Idle, nav, qt, 4), Some(QuantumPhase::Aligning));
    }

    #[test]
    fn identical_weapons_are_grouped() {
        let frame = FrameBuilder::new().pilot(VehicleType::Spaceship).build();
        let w = weapons_data(&frame).unwrap();
        let groups: Vec<_> = w
            .groups
            .iter()
            .map(|g| (g.name.as_str(), g.size, g.count, g.ready))
            .collect();
        assert_eq!(
            groups,
            [
                ("Klaus & Werner Laser Repeater", Some(3), 2, 2),
                ("Behring Laser Cannon", Some(2), 1, 1)
            ]
        );
    }

    #[test]
    fn events_are_counted_once() {
        let mut s = Snapshotter::new();
        let f = FrameBuilder::new()
            .header(3, 0)
            .on_foot()
            .event(GameEventType::ActorSpawn)
            .build();
        s.build(&ConnectionStatus::Connected, Some(&f), None, Instant::now());
        let snap = s.build(&ConnectionStatus::Connected, Some(&f), None, Instant::now());
        assert_eq!(snap.data.events.len(), 1);
        assert_eq!(snap.data.events[0].kind, "ACTOR_SPAWN");
    }

    #[test]
    fn offline_snapshot() {
        let mut s = Snapshotter::new();
        let snap = s.build(
            &ConnectionStatus::disconnected(),
            None,
            None,
            Instant::now(),
        );
        assert_eq!(snap.context, Context::Offline);
        assert!(snap.fields.is_empty());
    }
}
