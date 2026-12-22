<script lang="ts">
  // Flying or driving. A fixed grid on monitors (wide/standard), so every value keeps its
  // place, quantum jump included: navigation and the ship on top; power, flight control,
  // weapons and the contract below. The bar shows the same panels side by side; portrait
  // lets them flow.
  import Panel from '../components/Panel.svelte';
  import Meter from '../components/Meter.svelte';
  import Readout from '../components/Readout.svelte';
  import Flags from '../components/Flags.svelte';
  import Annunciators from '../components/Annunciators.svelte';
  import ShieldFaces from '../components/ShieldFaces.svelte';
  import QuantumBar from '../components/QuantumBar.svelte';
  import Location from '../components/Location.svelte';
  import Weapons from '../components/Weapons.svelte';
  import Contract from '../components/Contract.svelte';
  import Compass from '../components/Compass.svelte';
  import VerticalSpeed from '../components/VerticalSpeed.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { Arranger, layout } from '../lib/layout.svelte';
  import { display } from '../lib/profile.svelte';
  import { fieldLabel, t, value } from '../lib/i18n/index.svelte';

  const snap = $derived(telemetry.snap);
  const ship = $derived(snap?.context.kind === 'pilot' && snap.context.vehicle === 'ship');
  const quantum = $derived(snap?.sub.quantum);
  const hasWeapons = $derived(snap?.data.present.weapons ?? false);
  const vehicle = $derived(snap?.data.vehicle);
  const master = $derived(telemetry.field('master_mode'));
  // In SCM the quantum drive is offline: hydrogen takes its place in the lead box.
  const scm = $derived(master?.text === 'SCM' && !quantum);
  // The bar has room for few panels: power and flight control share one there.
  const bar = $derived(display.layout === 'bar');
  // Small screens (800×480, tablets) keep the flowing panels: the grid would cramp them.
  const grid = $derived(display.layout === 'wide');
  const POWER = ['pwr_plants', 'pwr_engines', 'pwr_shields', 'pwr_weapons', 'pwr_coolers', 'pwr_life_support', 'pwr_sensors', 'pwr_shield_emitters', 'pwr_gravity_gen'];
  const IFCS = ['ifcs_coupled', 'ifcs_g_safe', 'ifcs_esp', 'ifcs_cruise', 'ifcs_speed_limiter', 'ifcs_prox_assist', 'ifcs_gravity_comp', 'lights', 'doors_lock'];
  const mode = $derived(value(snap?.sub.operator_mode?.replaceAll('_', ' ')));
  // Some vehicles (the Anvil Ballista, for one) come without a vehicle frame: no speed, no
  // hull. Then only the seat name, the weapons and the character are known.
  const hasVehicle = $derived(snap?.data.present.vehicle ?? false);
  const seat = $derived(snap?.data.actor?.seat);

  // Slots in their designed order; the bar has its own set (power and flight control share one,
  // weapons and contract stack in `side`).
  const designed = $derived(
    bar ? ['nav', 'ship', 'systems', 'side'] : ['nav', 'ship', 'systems', 'contract', ...(hasWeapons ? ['weapons'] : [])],
  );
  const order = $derived(layout.order('pilot', designed));
  const arr = new Arranger('pilot', () => order);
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
<div class={grid ? 'pilot' : 'panels'}>
  {#each order as id, i (id)}
    <div
      class={['cell', designed[i], { alone: designed[i] === 'contract' && !hasWeapons, picked: arr.from === i, over: arr.from !== null && arr.over === i && arr.over !== arr.from }]}
      data-slot={i}
      role="group"
      onpointerdown={(e) => arr.down(e, i)}
    >
      {@render panel(id)}
    </div>
  {/each}
</div>

<!-- The panels; which slot each one sits in is the user's arrangement (lib/layout.svelte.ts). -->
{#snippet panel(id: string)}
  {#if id === 'nav'}
    <Panel title={t('panel.navigation')} span={2} accent stretch>
      {#snippet aside()}
        {#if master}<span class="master">{fieldLabel(telemetry.def('master_mode'), 'master_mode')}: <b>{value(master.text)}</b></span>{/if}
        {#if mode}<span class="mode" title={t('pilot.seat_mode')}>{mode}</span>{/if}
      {/snippet}
      <div class="navc">
      <div class="flight">
        <Readout id="speed" size="xl" />
        <div class="cols" style:--n={3}>
          <Readout id="radar_alt" size="l" />
          <VerticalSpeed />
          <Readout id="g_current" size="l" />
        </div>
      </div>
      <Compass />
      <div class="fuel">
        {#if ship && !scm}
          <QuantumBar />
        {:else}
          <div class="box"><Meter id="h2_fuel" size="l" /></div>
        {/if}
        <div class="fuel-row">
          {#if ship && scm}<Meter id="qt_fuel" tone="info" />{:else if ship}<Meter id="h2_fuel" />{/if}
          <Meter id="boost_reserves" />
          <Flags ids={['boost_engaged', 'is_landed', 'gear']} columns={3} />
        </div>
      </div>
      <div class="foot"><Location inline /></div>
      </div>
    </Panel>
  {:else if id === 'ship'}
    <Panel title={vehicle?.name || t('panel.vehicle')} stretch>
      {#if ship}<ShieldFaces />{/if}
      <Meter id="hull" />
      {#if ship}<Meter id="shields" tone="info" />{/if}
      <Annunciators columns={5} />
    </Panel>
  {:else if id === 'systems' && bar}
    <Panel title={t('panel.systems')} stretch>
      <Flags ids={[...POWER.slice(0, 6), ...IFCS.slice(0, 6)]} columns={3} fill />
    </Panel>
  {:else if id === 'systems'}
    <Panel title={t('panel.power')} stretch>
      <Flags ids={POWER} columns={3} fill />
    </Panel>
    <Panel title={t('panel.flight_control')} stretch>
      <Flags ids={IFCS} columns={3} fill />
    </Panel>
  {:else if id === 'side'}
    {#if hasWeapons}
      <Panel title={t('panel.weapons')} stretch>
        <Weapons max={3} />
      </Panel>
    {/if}
    <Panel title={t('panel.contract')}>
      <Contract />
    </Panel>
  {:else if id === 'contract'}
    <Panel title={t('panel.contract')} stretch>
      <Contract full />
    </Panel>
  {:else if id === 'weapons'}
    <Panel title={t('panel.weapons')} stretch>
      <Weapons max={8} />
    </Panel>
  {/if}
{/snippet}
{/if}

<style>
  .position { font-size: var(--fs-xxl); font-weight: 700; color: var(--accent); line-height: 1; }
  .note { color: var(--muted); font-size: var(--fs-s); margin: 0; }
  .modes { display: flex; align-items: flex-end; justify-content: space-between; gap: var(--u); }
  .master { font-family: var(--font-display); font-size: var(--fs-m); font-weight: 600; letter-spacing: 0.06em; white-space: nowrap; }
  .master b { color: var(--text); }
  .mode {
    font-family: var(--font-display);
    font-size: var(--fs-m);
    font-weight: 600;
    letter-spacing: 0.1em;
    padding: 0.05em 0.7em;
    border: 1px solid var(--accent);
    border-radius: calc(var(--radius) * 0.5);
    color: var(--accent);
    white-space: nowrap;
  }

  /* Monitors: a fixed 12-column grid that fills the screen. */
  .pilot {
    height: 100%;
    display: grid;
    grid-template-columns: repeat(12, minmax(0, 1fr));
    grid-template-rows: minmax(min-content, 1.15fr) minmax(min-content, 1fr);
    gap: var(--gap);
    font-size: var(--fs);
    overflow-y: auto;
  }
  .pilot .nav { grid-column: span 7; }
  .pilot .ship { grid-column: span 5; }
  .pilot .systems, .pilot .contract, .pilot .weapons { grid-column: span 4; }
  .pilot .contract.alone { grid-column: span 8; }
  .cell { display: flex; flex-direction: column; gap: var(--gap); min-width: 0; min-height: 0; }
  .cell > :global(.panel) { flex: 1; }
  .cell > :global(.panel:not(.stretch)) { flex: none; }
  .panels .cell { display: contents; }

  /* The bar: the same cells side by side. */
  :global([data-layout='bar']) .panels .cell { display: flex; }
  :global([data-layout='bar']) .nav { flex: 3.2 1 0; }
  :global([data-layout='bar']) .ship { flex: 1.5 1 0; }
  :global([data-layout='bar']) .systems { flex: 1.9 1 0; }
  :global([data-layout='bar']) .side { flex: 2 1 0; }

  /* The navigation content sizes itself by its own width, wherever the panel ends up. */
  .navc { flex: 1; display: flex; flex-direction: column; gap: var(--u); container-type: inline-size; min-height: 0; }
  .flight { margin-block: auto; display: flex; align-items: flex-end; justify-content: space-between; gap: calc(var(--u) * 3); flex-wrap: wrap; }
  .flight .cols { flex: 1 1 calc(var(--fs) * 22); max-width: calc(var(--fs) * 30); }
  .fuel { display: flex; flex-direction: column; gap: var(--u); }
  .fuel-row { display: grid; grid-template-columns: 1fr 1fr 1.5fr; gap: var(--u) calc(var(--u) * 2); align-items: center; }
  .box { padding: calc(var(--u) * 1.4) calc(var(--u) * 2); border: 1px solid var(--line); border-radius: calc(var(--radius) * 0.6); background: var(--raised); }
  .foot { margin-top: auto; padding-top: var(--u); }
  @container (max-width: 62em) {
    .fuel-row { grid-template-columns: 1fr 1fr; }
    .fuel-row :global(.flags) { grid-column: 1 / -1; }
  }
</style>
