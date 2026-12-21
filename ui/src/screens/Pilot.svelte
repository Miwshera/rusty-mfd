<script lang="ts">
  // Flying or driving: navigation and the state of the vehicle first, weapons after.
  // During quantum travel the jump takes the lead panel.
  import Panel from '../components/Panel.svelte';
  import Meter from '../components/Meter.svelte';
  import Readout from '../components/Readout.svelte';
  import Flags from '../components/Flags.svelte';
  import Annunciators from '../components/Annunciators.svelte';
  import ShieldFaces from '../components/ShieldFaces.svelte';
  import QuantumBar from '../components/QuantumBar.svelte';
  import Location from '../components/Location.svelte';
  import Weapons from '../components/Weapons.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { display } from '../lib/profile.svelte';
  import { t, value } from '../lib/i18n/index.svelte';

  const snap = $derived(telemetry.snap);
  const ship = $derived(snap?.context.kind === 'pilot' && snap.context.vehicle === 'ship');
  const quantum = $derived(snap?.sub.quantum);
  const hasWeapons = $derived(snap?.data.present.weapons ?? false);
  const vehicle = $derived(snap?.data.vehicle);
  const faces = $derived(vehicle?.shield_faces.length ?? 0);
  // The bar has room for few panels: power and flight control share one there.
  const bar = $derived(display.layout === 'bar');
  const POWER = ['pwr_plants', 'pwr_engines', 'pwr_shields', 'pwr_weapons', 'pwr_coolers', 'pwr_life_support', 'pwr_sensors', 'pwr_shield_emitters', 'pwr_gravity_gen'];
  const IFCS = ['ifcs_coupled', 'ifcs_g_safe', 'ifcs_esp', 'ifcs_cruise', 'ifcs_speed_limiter', 'ifcs_prox_assist', 'ifcs_gravity_comp', 'lights', 'doors_lock'];
  const mode = $derived(value(snap?.sub.operator_mode?.replaceAll('_', ' ')));
  // Some vehicles (the Anvil Ballista, for one) come without a vehicle frame: no speed, no
  // hull. Then only the seat name, the weapons and the character are known.
  const hasVehicle = $derived(snap?.data.present.vehicle ?? false);
  const seat = $derived(snap?.data.actor?.seat);
</script>

{#if !hasVehicle}
<div class="panels">
  <Panel title={seat?.vehicle || t('panel.vehicle')} span={2} accent>
    <div class="modes">
      <span class="position">{value(seat?.position) || t('context.pilot')}</span>
      {#if mode}<span class="mode" title={t('pilot.seat_mode')}>{mode}</span>{/if}
    </div>
    <p class="note">{t('pilot.no_vehicle_data')}</p>
    <Location />
  </Panel>
  {#if hasWeapons}
    <Panel title={t('panel.weapons')} span={2}>
      <Weapons max={6} />
    </Panel>
  {/if}
  <Panel title={t('panel.vitals')}>
    <Meter id="health" />
    <Readout id="heart_rate" />
  </Panel>
</div>
{:else}
<div class="panels">
  {#if quantum}
    <Panel title={t('panel.quantum')} span={3} accent>
      <QuantumBar />
    </Panel>
  {/if}

  <Panel title={t('panel.navigation')} span={quantum ? 1 : 2} accent={!quantum}>
    <Readout id="speed" size={quantum ? 'l' : 'xl'} />
    <div class="modes">
      <Readout id="master_mode" size="s" />
      {#if mode}<span class="mode" title={t('pilot.seat_mode')}>{mode}</span>{/if}
    </div>
    <div class="cols" style:--n={quantum ? 2 : 4}>
      <Readout id="heading" />
      <Readout id="radar_alt" />
      <Readout id="vsi" />
      <Readout id="g_current" />
    </div>
    {#if ship && !quantum}<QuantumBar compact />{/if}
    <Location />
  </Panel>

  <Panel title={vehicle?.name || t('panel.vehicle')}>
    {#if faces > 1}<ShieldFaces />{/if}
    <Meter id="hull" />
    {#if ship}<Meter id="shields" />{/if}
    <Annunciators columns={5} />
  </Panel>

  <Panel title={t('panel.fuel')}>
    <Meter id="h2_fuel" />
    {#if ship}<Meter id="qt_fuel" />{/if}
    <Meter id="boost_reserves" />
    <Flags ids={['boost_engaged', 'is_landed', 'gear']} columns={3} />
  </Panel>

  {#if !quantum}
    {#if bar}
      <Panel title={t('panel.systems')}>
        <Flags ids={POWER.slice(0, 6)} columns={3} />
        <Flags ids={IFCS.slice(0, 6)} columns={3} />
      </Panel>
    {:else}
      <Panel title={t('panel.power')}>
        <Flags ids={POWER} columns={3} />
      </Panel>
      <Panel title={t('panel.flight_control')}>
        <Flags ids={IFCS} columns={3} />
      </Panel>
    {/if}

    {#if hasWeapons}
      <Panel title={t('panel.weapons')}>
        <Weapons max={5} />
      </Panel>
    {/if}
  {/if}
</div>
{/if}

<style>
  .position { font-size: var(--fs-xxl); font-weight: 700; color: var(--accent); line-height: 1; }
  .note { color: var(--muted); font-size: var(--fs-s); margin: 0; }
  .modes { display: flex; align-items: flex-end; justify-content: space-between; gap: var(--u); }
  .mode {
    font-size: var(--fs-xs);
    letter-spacing: 0.1em;
    padding: 0.2em 0.6em;
    border: 1px solid color-mix(in srgb, var(--accent) 60%, var(--line));
    border-radius: 999px;
    color: var(--accent);
    white-space: nowrap;
  }
</style>
