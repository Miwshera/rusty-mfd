// Mirrors of the Rust types the server sends (mfd-core snapshot.rs, profiles.rs, mfd-server).

export type Layout = 'bar' | 'wide' | 'standard' | 'portrait';
export type Density = 'compact' | 'normal' | 'comfortable';

export interface DisplayProfile {
  id: string;
  name: string;
  width: number;
  height: number;
  touch: boolean;
  layout: Layout;
  density: Density;
  /** Fill the window; width/height are only the initial window size. */
  fill?: boolean;
}

export interface ProfileEntry extends DisplayProfile {
  origin: 'builtin' | 'user' | 'custom';
}

export interface Limits {
  warning: number | null;
  danger: number | null;
  critical: number | null;
}

export interface FieldDef {
  id: string;
  label: string;
  long_label?: string;
  unit?: string;
  kind: 'scalar' | 'ratio01' | 'gauge' | 'enum' | 'bool' | 'count';
  group: 'vehicle' | 'actor' | 'weapons' | 'turret' | 'game' | 'force_feedback' | 'other';
  source: string;
  low?: Limits;
  high?: Limits;
  toggle_action?: string;
}

export type Level = 'warning' | 'danger' | 'critical';

export interface Reading {
  text: string;
  value?: number;
  max?: number;
  on?: boolean;
  level?: Level;
  state?: string;
}

export type VehicleKind = 'ship' | 'ground' | 'gravlev' | 'boat' | 'unknown';

export type Context =
  | { kind: 'offline' | 'connecting' | 'auth_failed' | 'menu' | 'loading' | 'no_character' }
  | { kind: 'on_foot' | 'eva' | 'turret' | 'crew' | 'seated' }
  | { kind: 'pilot'; vehicle: VehicleKind };

export type ContextKind = Context['kind'];

export interface SubState {
  quantum: 'aligning' | 'traveling' | 'cooldown' | null;
  /** While loading: where to, if the game tells. */
  loading: 'menu' | 'universe' | 'game' | null;
  operator_mode: string | null;
  menu_open: boolean;
}

export interface QuantumData {
  /** The game's raw state (OFF, IDLE, TRAVELING, COOLDOWN; ALIGNING is never sent). */
  state: string;
  /** What to show; spool and calibration happen in `aligning`. */
  phase: 'aligning' | 'traveling' | 'cooldown' | null;
  /** Seconds in the current phase (the game sends no cooldown progress). */
  phase_s?: number;
  spool: number;
  calibration: number;
  destination?: string;
  eta_s?: number;
  remaining_m?: number;
  total_m?: number;
  progress?: number;
}

export interface Data {
  present: {
    vehicle: boolean;
    actor: boolean;
    weapons: boolean;
    turret: boolean;
    force_feedback: boolean;
    debug: boolean;
  };
  quantum?: QuantumData;
  vehicle?: { name: string; manufacturer: string; class_name: string; shield_faces: number[] };
  actor?: {
    player_name: string;
    location: string[];
    /** The last exact place, while the game only names the star system (aboard ships). */
    last_place?: { name: string; age_s: number };
    jurisdiction?: string;
    armistice_zone: boolean;
    seat_name: string;
    /** The seat name made readable, e.g. vehicle "Anvil Ballista", position "Driver". */
    seat?: { vehicle: string; position: string };
  };
  weapons?: {
    preset_index: number;
    preset_name: string;
    weapons: { name: string; powered: boolean; ready: boolean; in_preset: boolean }[];
    /** Identical weapons together, with readable names. */
    groups: {
      name: string;
      size?: number;
      count: number;
      ready: number;
      powered: number;
      in_preset: number;
    }[];
    countermeasures: { kind: string; amount: number }[];
    fallback_convergence: boolean;
  };
  contract?: {
    title: string;
    giver: string;
    objective?: string;
    completed: number;
    total: number;
    ends_at_unix_ms?: number;
  };
  events: { kind: string; sequence: number; game_time_ms: number }[];
  game: {
    game_mode: string;
    menu_open: boolean;
    /** Debug statistics the catalog has no field for; while the game sends debug info. */
    debug?: {
      vram_budget_mb?: number;
      net_in_bps?: number;
      net_out_bps?: number;
      server_min_frame_ms?: number;
      server_max_frame_ms?: number;
      server_hitches?: number;
      universe_time_ms: number;
      shard_id?: string;
      shard_name?: string;
    };
  };
}

export interface Snapshot {
  seq: number;
  game_time_ms?: number;
  status: { state: 'offline' | 'connecting' | 'connected' | 'auth_failed'; error?: string };
  context: Context;
  sub: SubState;
  fields: Record<string, Reading>;
  data: Data;
  /** Most urgent first. */
  alerts: Alert[];
}

export interface Alert {
  id: string;
  level: 'warning' | 'critical';
  /** English; the UI translates by `id` and fills in `params`. */
  title: string;
  detail: string;
  params?: Record<string, number>;
}

export type Mode = { kind: 'live' } | { kind: 'mock'; name: string } | { kind: 'replay'; name: string };

export interface Hello {
  type: 'hello';
  version: string;
  mode: Mode;
  profile: DisplayProfile;
  catalog: FieldDef[];
}

export interface Units {
  speed: 'kmh' | 'mph' | 'ms';
  temperature: 'celsius' | 'fahrenheit';
}

export interface Info {
  version: string;
  mode: Mode;
  game_addr: string;
  /** The address in use, which the command line can set for one run. */
  active_addr: string;
  has_passphrase: boolean;
  profile: string;
  units: Units;
  server: {
    bind: string;
    port: number;
    token: string;
    lan_urls: string[];
    /** Other devices may connect (as chosen, even while `port_in_use` keeps them out). */
    remote: boolean;
    /** This device may change the address (it is the computer that runs RustyMFD). */
    can_change: boolean;
    /** The chosen port, if it was taken at the start: `port` is then a substitute. */
    port_in_use?: number;
  };
  /** The app window, when RustyMFD runs with one. */
  window?: {
    fullscreen: boolean;
    /** The system has a tray the window can hide in. */
    tray: boolean;
    on_close: OnClose;
    start_minimized: boolean;
    /** In front of all other windows. */
    always_on_top: boolean;
    /** Taps in the fullscreen window take the focus from the game. */
    tap_takes_focus: boolean;
    /** Starts when the user logs in; missing if the system has no way to do that. */
    autostart?: boolean;
  };
  launcher: {
    /** The button can start it. */
    found: boolean;
    /** This device may set the path (it is the computer that runs RustyMFD). */
    can_change: boolean;
    /** Only on that computer. */
    path?: string;
    /** The usual path, not one from the settings. */
    default: boolean;
  };
}

/** `/api/rsi-status`: RSI's services, see mfd-core rsi_status.rs. */
export interface RsiStatus {
  /** Off in the settings: nothing is asked or shown. */
  show: boolean;
  loading: boolean;
  /** The last request failed; there is no report then. */
  failed: boolean;
  report: {
    services: { name: string; level: 'operational' | 'maintenance' | 'degraded' | 'partial' | 'major' | 'unknown' }[];
    /** Titles of the open incidents, in English. */
    issues: string[];
  } | null;
}

/** The weather in groups, see mfd-core weather.rs. */
export type Condition =
  | 'clear' | 'partly_cloudy' | 'cloudy' | 'fog' | 'light_rain' | 'rain' | 'sleet' | 'snow' | 'thunder';

/** `/api/weather`, in the units of the settings. */
export interface Weather {
  /** Empty: no place chosen, the weather is off. */
  location: string;
  loading: boolean;
  temp_unit: string;
  /** Seconds since 1970. */
  updated: number | null;
  error: 'not_found' | 'unavailable' | null;
  report: {
    /** The place wttr.in found. */
    place: string;
    condition: Condition;
    temp: number;
    feels: number;
    wind: number;
    wind_unit: string;
    wind_dir: string;
    humidity: number;
    pressure: number;
    precip: number;
    sunrise: string | null;
    sunset: string | null;
    today: { condition: Condition; max: number; min: number };
    tonight: { condition: Condition; temp: number };
    tomorrow: { condition: Condition; max: number; min: number };
  } | null;
}

/** What closing the app window does. */
export type OnClose = 'ask' | 'tray' | 'quit';

/** `/api/update`: see mfd-core update.rs. */
export interface UpdateStatus {
  current: string;
  latest?: string;
  notes?: string;
  release_url: string;
  install: 'windows_installer' | 'app_image' | 'portable' | 'unmanaged';
  /** An installed copy, asked from the computer that runs rusty-mfd. */
  can_install: boolean;
  checks_enabled: boolean;
  state:
    | { kind: 'idle' | 'checking' | 'up_to_date' | 'available' | 'installing' }
    | { kind: 'downloading'; percent: number | null }
    | { kind: 'error'; message: string };
}

/** `/api/actions`: the game actions RustyMFD offers now. */
export interface ActionsInfo {
  /** Switched on in the settings. */
  enabled: boolean;
  /** This device may switch them (it is the computer that runs RustyMFD). */
  can_enable: boolean;
  /** The game offers actions at all. */
  game: boolean;
  available: { name: string; holdable: boolean }[];
  /** The user's favourite emotes, for all devices; null: the default ones. */
  emote_favourites: string[] | null;
}

/** The game's answer to a triggered action. */
export type TriggerStatus = 'ok' | 'filtered' | 'rate_limited' | 'unknown' | 'inactive' | 'hold_not_allowed' | 'failed';
