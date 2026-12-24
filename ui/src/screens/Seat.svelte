<script lang="ts">
  // At the controls of a vehicle that sends no vehicle data (in 5.0 the Argo CSV and the Anvil
  // Ballista, for two): no speed, no hull. Known are the seat, the weapons and the character.
  import Panel from '../components/Panel.svelte';
  import Weapons from '../components/Weapons.svelte';
  import WeaponsHead from '../components/WeaponsHead.svelte';
  import { display } from '../lib/profile.svelte';
  import SlotGrid, { type Slot, type Tall } from '../components/SlotGrid.svelte';
  import VitalsPanel from '../components/VitalsPanel.svelte';
  import LocationPanel from '../components/LocationPanel.svelte';
  import ContractPanel from '../components/ContractPanel.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { hasWeapons } from '../lib/format';
  import { t, value } from '../lib/i18n/index.svelte';
  import Flags from '../components/Flags.svelte';
  import ActionGrid from '../components/ActionGrid.svelte';
  import { actions } from '../lib/actions.svelte';
  import { VEHICLE, WEAPON_SWITCHES } from '../lib/actionlists';

  const snap = $derived(telemetry.snap);
  const seat = $derived(snap?.data.actor?.seat);
  const mode = $derived(value(snap?.sub.operator_mode?.replaceAll('_', ' ')));
  const armed = $derived(hasWeapons(snap));
  // Game actions on: the vehicle's buttons under the seat, the weapon settings as switches.
  const vehicleActions = $derived(VEHICLE.map((a) => ({ ...a, label: t(a.label) })));
  const WEAPON_SETTINGS = Object.keys(WEAPON_SWITCHES);
  const weaponSwitches = $derived(
    WEAPON_SETTINGS.some((id) => {
      const s = WEAPON_SWITCHES[id];
      return typeof s === 'string' && actions.has(s) && telemetry.field(id) !== undefined;
    }),
  );

  const contract = $derived(!!snap?.data.contract);
  const designed = $derived([
    'seat',
    ...(armed ? ['weapons'] : []),
    'vitals',
    'location',
    ...(contract ? ['contract'] : []),
  ]);
  // Monitors: the seat (and the weapons) on top, the rest below.
  const slots = $derived.by<Slot[]>(() => {
    const top: Slot[] = armed
      ? [{ wide: 6, portrait: 2, bar: 1.4 }, { wide: 6, portrait: 2, bar: 1.4 }]
      : [{ wide: 7, portrait: 2, bar: 1.5 }];
    // Without weapons the vitals join the seat on top.
    const rest = armed ? ['vitals', 'location', ...(contract ? ['contract'] : [])] : ['location', ...(contract ? ['contract'] : [])];
    const w = 12 / rest.length;
    const below: Slot[] = rest.map((id) => ({ wide: w, portrait: id === 'contract' || rest.length === 1 ? 2 : 1, bar: 1.1 }));
    return armed ? [...top, ...below] : [...top, { wide: 5, portrait: 1, bar: 1 }, ...below];
  });
  // High bars: the seat (weapons below it), place and contract, vitals.
  const tall = $derived<Tall>({
    columns: '1000fr 700fr 704fr',
    areas: [
      `1 / 1 / span ${armed ? 6 : 12} / span 1`,
      ...(armed ? ['7 / 1 / span 6 / span 1'] : []),
      '1 / 3 / span 12 / span 1',
      `1 / 2 / span ${contract ? 8 : 12} / span 1`,
      ...(contract ? ['9 / 2 / span 4 / span 1'] : []),
    ],
  });
</script>

<SlotGrid screen="seat" {designed} {slots} {panel} {tall} />

<!-- The panels; which slot each one sits in is the user's arrangement (lib/layout.svelte.ts). -->
{#snippet panel(id: string)}
  {#if id === 'seat'}
    <Panel title={seat?.vehicle || t('panel.vehicle')} accent stretch center>
      {#snippet aside()}
        {#if mode}<span class="tag warn" title={t('pilot.seat_mode')}>{mode}</span>{/if}
      {/snippet}
      <div class="box"><div class="position">{value(seat?.position) || t('context.pilot')}</div></div>
      <ActionGrid items={vehicleActions} columns={armed && display.tall ? 5 : 3} />
      {#snippet foot()}<p class="note">{t('pilot.no_vehicle_data')}</p>{/snippet}
    </Panel>
  {:else if id === 'weapons' && armed}
    <Panel title={t('panel.weapons')} stretch center>
      {#snippet aside()}<WeaponsHead />{/snippet}
      <Weapons max={display.tall ? 6 : weaponSwitches ? 5 : 8} head={false} boxed columns={display.tall ? 2 : 1} />
      {#if weaponSwitches}<Flags ids={WEAPON_SETTINGS} columns={display.tall ? 6 : 3} actions={WEAPON_SWITCHES} />{/if}
    </Panel>
  {:else if id === 'vitals'}
    <VitalsPanel title={t('panel.vitals')} />
  {:else if id === 'location'}
    <LocationPanel />
  {:else if id === 'contract' && contract}
    <ContractPanel />
  {/if}
{/snippet}

<style>
  .box { container-type: inline-size; }
  .position {
    font-family: var(--font-display);
    font-size: min(var(--fs-hero), 12cqi);
    font-weight: 700;
    color: var(--accent);
    letter-spacing: 0.04em;
    line-height: 1;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .note { margin: 0; color: var(--muted); font-size: var(--fs-s); }
</style>
