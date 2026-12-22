// Sections of the data screen: the catalog fields of one sub-frame, split by what they are about.
// Decided by the field's source (a proto path or an extractor name), so new catalog fields land
// in a sensible section on their own; anything unknown goes to the group's last section.

import type { FieldDef } from './types';

export type Group = FieldDef['group'];

export const SECTIONS = {
  vehicle: ['flight', 'ifcs', 'hud', 'fuel', 'hull', 'quantum', 'power', 'annunciators', 'vehicle'],
  actor: ['vitals', 'environment', 'location', 'character'],
  weapons: ['weapon_settings', 'loadout'],
  turret: ['turret'],
  game: ['performance', 'network'],
  force_feedback: ['ff_angular', 'ff_linear', 'ff_effects'],
  other: ['other'],
} as const satisfies Record<Group, readonly string[]>;

export type Section = (typeof SECTIONS)[Group][number];

const starts = (s: string, ...prefixes: string[]) => prefixes.some((p) => s.startsWith(p));

export function sectionOf(d: FieldDef): Section {
  const s = d.source;
  switch (d.group) {
    case 'vehicle':
      if (starts(s, 'vehicle.state.flight.instruments.boost', 'vehicle.state.flight.instruments.hydrogen_fuel'))
        return 'fuel';
      if (starts(s, 'vehicle.state.flight.instruments.quantum_fuel', 'vehicle.state.quantum_travel')) return 'quantum';
      if (starts(s, 'vehicle.state.flight.instruments', 'vehicle.state.flight.state')) return 'flight';
      if (starts(s, 'vehicle.state.flight.settings.ifcs')) return 'ifcs';
      if (starts(s, 'vehicle.state.flight.settings')) return 'hud';
      if (starts(s, 'vehicle.state.health', 'vehicle.state.shields', 'ShieldFace')) return 'hull';
      if (starts(s, 'vehicle.state.power', 'AllPower')) return 'power';
      if (starts(s, 'vehicle.state.annunciators')) return 'annunciators';
      return 'vehicle';
    case 'actor':
      if (starts(s, 'actor.vitals')) return 'vitals';
      if (starts(s, 'actor.environment')) return 'environment';
      if (starts(s, 'Location', 'actor.state.location')) return 'location';
      return 'character';
    case 'weapons':
      return starts(s, 'weapons.settings') ? 'weapon_settings' : 'loadout';
    case 'turret':
      return 'turret';
    case 'game':
      return starts(s, 'game.debug.network', 'game.debug.server') ? 'network' : 'performance';
    case 'force_feedback':
      if (starts(s, 'force_feedback.angular')) return 'ff_angular';
      if (starts(s, 'force_feedback.linear')) return 'ff_linear';
      return 'ff_effects';
    default:
      return 'other';
  }
}
