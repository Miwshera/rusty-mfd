// Which game actions appear where (see the server's allowlist, mfd-core actions.rs). Labels are
// translation keys; screens translate them.
import type { MessageKey } from './i18n/en';

export interface ActionDef {
  name: string;
  label: MessageKey;
  icon?: string;
  /** Heading of the buttons that belong together. */
  group?: MessageKey;
}

/** Ship actions without a state of their own. */
export const SHIP: ActionDef[] = [
  { name: 'v_flightready', label: 'act.flight_ready', icon: 'power' },
  { name: 'v_invoke_ping', label: 'act.ping', icon: 'ping' },
  { name: 'v_scanning_trigger_scan', label: 'act.scan', icon: 'scan' },
  { name: 'v_atc_request', label: 'act.atc', icon: 'atc' },
  { name: 'v_target_hail', label: 'act.hail', icon: 'hail' },
  { name: 'v_toggle_docking_request', label: 'act.docking', icon: 'dock' },
  { name: 'v_ifcs_reset_gmeter_max', label: 'act.reset_g', icon: 'reset' },
];

/** The character, wherever it is. */
export const CHARACTER: ActionDef[] = [
  { name: 'toggleEquipHelmet', label: 'act.helmet', icon: 'helmet' },
  { name: 'visor_wipe', label: 'act.visor_wipe', icon: 'wipe' },
  { name: 'toggle_flashlight', label: 'act.flashlight', icon: 'flashlight' },
  { name: 'mobiglas', label: 'act.mobiglas', icon: 'mobiglas' },
  { name: 'v_starmap', label: 'act.star_map', icon: 'map' },
];

/** In a seat only these character actions work (helmet, visor and flashlight need standing up). */
export const SEATED: ActionDef[] = CHARACTER.filter((a) => a.name === 'mobiglas' || a.name === 'v_starmap');

/**
 * Vehicles that send no vehicle data (Spartan, MXC, Ballista, CSV): no lamps to make switches of,
 * so the toggles become buttons. Flight ready powers up and closes the doors there too.
 */
export const VEHICLE: ActionDef[] = [
  { name: 'v_flightready', label: 'act.flight_ready', icon: 'power' },
  { name: 'v_lights', label: 'act.lights', icon: 'light' },
  { name: 'v_power_toggle', label: 'act.power', icon: 'plug' },
  ...SEATED,
];

/** Seat modes, with the operator mode each one selects (snapshot `sub.operator_mode`). */
export const MODES: (ActionDef & { mode: string })[] = [
  { name: 'v_set_flight_mode', label: 'act.mode.flight', mode: 'FLIGHT' },
  { name: 'v_set_guns_mode', label: 'act.mode.guns', mode: 'COMBAT' },
  { name: 'v_set_scan_mode', label: 'act.mode.scan', mode: 'SCANNING' },
  { name: 'v_set_mining_mode', label: 'act.mode.mining', mode: 'MINING' },
  { name: 'v_set_salvage_mode', label: 'act.mode.salvage', mode: 'SALVAGE' },
  { name: 'v_set_quantum_mode', label: 'act.mode.quantum', mode: 'QUANTUM_NAVIGATION' },
  { name: 'v_set_refuel_mode', label: 'act.mode.refuel', mode: 'REFUEL' },
];

/** The actions of a seat mode, by operator mode. */
export const MODE_ACTIONS: Record<string, ActionDef[]> = {
  SALVAGE: [
    { name: 'v_salvage_focus_all_heads', label: 'act.salvage.focus_all', icon: 'focus', group: 'act.salvage.group.head' },
    { name: 'v_salvage_focus_left', label: 'act.salvage.focus_left', icon: 'left', group: 'act.salvage.group.head' },
    { name: 'v_salvage_focus_right', label: 'act.salvage.focus_right', icon: 'right', group: 'act.salvage.group.head' },
    { name: 'v_salvage_focus_fracture', label: 'act.salvage.fracture', icon: 'fracture', group: 'act.salvage.group.head' },
    { name: 'v_salvage_focus_disintegrate', label: 'act.salvage.disintegrate', icon: 'disintegrate', group: 'act.salvage.group.head' },
    { name: 'v_salvage_decrease_beam_spacing', label: 'act.salvage.spacing_less', icon: 'minus', group: 'act.salvage.group.beam' },
    { name: 'v_salvage_increase_beam_spacing', label: 'act.salvage.spacing_more', icon: 'plus', group: 'act.salvage.group.beam' },
    { name: 'v_salvage_toggle_beam_spacing_axis', label: 'act.salvage.spacing_axis', icon: 'swap', group: 'act.salvage.group.beam' },
    { name: 'v_salvage_cycle_modifiers_focused', label: 'act.salvage.modifiers', icon: 'sliders', group: 'act.salvage.group.beam' },
    { name: 'v_salvage_toggle_gimbal_mode', label: 'act.salvage.gimbal', icon: 'gimbal', group: 'act.salvage.group.aim' },
    { name: 'v_salvage_reset_gimbal', label: 'act.salvage.reset_gimbal', icon: 'reset', group: 'act.salvage.group.aim' },
    { name: 'tractor_beam_vehicle_decrease_distance', label: 'act.tractor_closer', icon: 'closer', group: 'act.salvage.group.tractor' },
    { name: 'tractor_beam_vehicle_increase_distance', label: 'act.tractor_farther', icon: 'farther', group: 'act.salvage.group.tractor' },
  ],
  MINING: [
    { name: 'v_mining_use_consumable1', label: 'act.mining.consumable1', icon: 'consumable' },
    { name: 'v_mining_use_consumable2', label: 'act.mining.consumable2', icon: 'consumable' },
    { name: 'v_mining_use_consumable3', label: 'act.mining.consumable3', icon: 'consumable' },
    { name: 'v_toggle_mining_laser_type', label: 'act.mining.laser_type', icon: 'laser' },
  ],
  SCANNING: [
    { name: 'v_dec_scan_focus_level', label: 'act.scan.focus_less', icon: 'minus' },
    { name: 'v_inc_scan_focus_level', label: 'act.scan.focus_more', icon: 'plus' },
    { name: 'v_scanning_trigger_scan', label: 'act.scan', icon: 'scan' },
  ],
};

/** The favourite emotes until the user picks others (lib/emotes.svelte.ts). */
export const DEFAULT_FAVOURITES = ['atease', 'clap', 'point', 'salute', 'sit', 'wave'];
/** The screens have room for one row of them (see the server, mfd-core actions.rs). */
export const MAX_FAVOURITES = 6;
/** All emotes in the game's order. */
export const EMOTES = [
  'agree', 'angry', 'atease', 'attention', 'blah', 'bored', 'bow', 'burp', 'cheer', 'chicken',
  'clap', 'come', 'cry', 'dance', 'disagree', 'failure', 'flex', 'flirt', 'gasp', 'gloat', 'greet',
  'laugh', 'launch', 'point', 'rude', 'salute', 'sit', 'sleep', 'smell', 'taunt', 'threaten',
  'wait', 'wave', 'whistle',
];

/**
 * Lamps with a switch: field id → action, or [turn on, turn off] for a switch whose toggle does
 * not work. Proximity assist has no switch: the game ignores its toggle, on and off actions
 * (2026-12-22, Anvil Arrow; the in-game MFD works).
 */
export type Switch = string | [on: string, off: string];

export const POWER_SWITCHES: Record<string, Switch> = {
  pwr_engines: 'v_power_toggle_thrusters',
  pwr_shields: 'v_power_toggle_shields',
  pwr_weapons: 'v_power_toggle_weapons',
};
export const FLIGHT_SWITCHES: Record<string, Switch> = {
  ifcs_coupled: 'v_ifcs_vector_decoupling_toggle',
  ifcs_g_safe: 'v_ifcs_toggle_gforce_safety',
  ifcs_esp: 'v_ifcs_toggle_esp',
  ifcs_speed_limiter: 'v_ifcs_speed_limiter_toggle',
  ifcs_gravity_comp: 'v_ifcs_gravity_compensation_toggle',
  lights: 'v_lights',
  doors_lock: 'v_toggle_all_doorlocks',
  doors_open: 'v_toggle_all_doors',
  light_amp: 'v_light_amplification_toggle',
  gear: 'v_toggle_landing_system',
  vtol: 'v_vtol_toggle',
};
export const WEAPON_SWITCHES: Record<string, Switch> = {
  wpn_gimbal: 'v_weapon_gimbals_state_toggle',
  wpn_stagger: 'v_weapon_staggered_fire_toggle',
  wpn_prec_lines: 'v_weapon_pip_prec_line_toggle',
  wpn_pip_fade: 'v_weapon_pip_fade_toggle',
  wpn_single_pip: 'v_weapon_pip_combination_type_toggle',
  wpn_lag_pip: 'v_weapon_pip_toggle_lead_lag',
};
/** Every lamp switch, for screens that pass one map. */
export const SWITCHES = { ...POWER_SWITCHES, ...FLIGHT_SWITCHES, ...WEAPON_SWITCHES };
