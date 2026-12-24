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
  import { hasWeapons as armed } from '../lib/format';
  import Tap from '../components/Tap.svelte';
  import ActionGrid from '../components/ActionGrid.svelte';
  import WeaponsHead from '../components/WeaponsHead.svelte';
  import { actions } from '../lib/actions.svelte';
  import { SEATED, SHIP, SWITCHES } from '../lib/actionlists';

  const snap = $derived(telemetry.snap);
  const ship = $derived(snap?.context.kind === 'pilot' && snap.context.vehicle === 'ship');
  const quantum = $derived(snap?.sub.quantum);
  // A weapons frame without weapons (Caterpillar pilot, CSV) gets no panel.
  const hasWeapons = $derived(armed(snap));
  const vehicle = $derived(snap?.data.vehicle);
  const master = $derived(telemetry.field('master_mode'));
  // In SCM the quantum drive is offline: hydrogen takes its place in the lead box.
  const scm = $derived(master?.text === 'SCM' && !quantum);
  const bar = $derived(display.layout === 'bar');
  // Bars from 440 px (Lian Li 480, Xeneon Edge 720) have room for power and flight control as two
  // panels; on lower ones they share one.
  const shortBar = $derived(bar && display.height < 440);
  // High bars (Xeneon Edge) have a design of their own: larger controls, the contract in the
  // navigation panel, weapons and actions side by side with the switches first.
  const tall = $derived(display.tall);
  const POWER_TALL = ['pwr_engines', 'pwr_shields', 'pwr_weapons', 'pwr_plants', 'pwr_coolers', 'pwr_life_support', 'pwr_sensors', 'pwr_shield_emitters', 'pwr_gravity_gen'];
  const IFCS_TALL = ['ifcs_coupled', 'ifcs_g_safe', 'ifcs_esp', 'ifcs_speed_limiter', 'ifcs_gravity_comp', 'lights', 'ifcs_cruise', 'ifcs_prox_assist', 'doors_lock'];
  const alert = $derived((snap?.alerts?.length ?? 0) > 0);
  // Small screens (800×480, tablets) keep the flowing panels: the grid would cramp them.
  const grid = $derived(display.layout === 'wide');
  const POWER = ['pwr_plants', 'pwr_engines', 'pwr_shields', 'pwr_weapons', 'pwr_coolers', 'pwr_life_support', 'pwr_sensors', 'pwr_shield_emitters', 'pwr_gravity_gen'];
  const IFCS = ['ifcs_coupled', 'ifcs_g_safe', 'ifcs_esp', 'ifcs_cruise', 'ifcs_speed_limiter', 'ifcs_prox_assist', 'ifcs_gravity_comp', 'lights', 'doors_lock'];
  const mode = $derived(value(snap?.sub.operator_mode?.replaceAll('_', ' ')));
  const WEAPON_SETTINGS = ['wpn_gimbal', 'wpn_stagger', 'wpn_prec_lines', 'wpn_pip_fade', 'wpn_single_pip', 'wpn_lag_pip'];
  // Game actions on: buttons join the panels (off, the screen is exactly as before).
  const tr = (list: typeof SHIP) => list.map((a) => ({ ...a, label: t(a.label) }));
  const shipActions = $derived(tr(ship ? [...SHIP, ...SEATED] : SEATED));
  // The bar has room for four.
  const barActions = $derived(tr(SHIP.filter((a) => ['v_flightready', 'v_invoke_ping', 'v_scanning_trigger_scan', 'v_atc_request'].includes(a.name))));
  const weaponSettings = $derived(WEAPON_SETTINGS.some((id) => { const s = SWITCHES[id]; return typeof s === 'string' && actions.has(s); }));

  // Slots in their designed order; the bar has its own set (weapons and contract stack in
  // `side`).
  const designed = $derived(
    bar ? ['nav', 'ship', 'systems', 'side'] : ['nav', 'ship', 'systems', 'contract', ...(hasWeapons ? ['weapons'] : [])],
  );
  const order = $derived(layout.order('pilot', designed));
  const arr = new Arranger('pilot', () => order);
</script>

<div class={[grid ? 'pilot' : 'panels', { tall }]}>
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
  {#if id === 'nav' && tall}
    <Panel title={t('panel.navigation')} accent stretch>
      {#snippet aside()}
        {#if master}<Tap tile name="v_master_mode_cycle" watch={() => telemetry.field('master_mode')?.text}>{fieldLabel(telemetry.def('master_mode'), 'master_mode')}: {value(master.text)}</Tap>{/if}
        {#if mode}<Tap tile name="v_operator_mode_cycle_forward" watch={() => telemetry.snap?.sub.operator_mode}><span title={t('pilot.seat_mode')}>{mode}</span></Tap>{/if}
      {/snippet}
      <div class="flight">
        <Readout id="speed" size="xl" />
        <div class="cols" style:--n={3}>
          <Readout id="radar_alt" size="l" />
          <VerticalSpeed />
          <Tap name="v_ifcs_reset_gmeter_max"><Readout id="g_current" size="l" /></Tap>
        </div>
      </div>
      <Compass />
      {#if ship && !scm}
        <Tap name="v_toggle_qdrive_engagement" block watch={() => telemetry.snap?.sub.quantum}><QuantumBar compact /></Tap>
      {:else}
        <div class="box lead"><Meter id="h2_fuel" /></div>
      {/if}
      <div class="cols fuels" style:--n={ship ? 2 : 1}>
        {#if ship && scm}<Meter id="qt_fuel" tone="info" />{:else if ship}<Meter id="h2_fuel" />{/if}
        <Meter id="boost_reserves" />
      </div>
      <Flags ids={['boost_engaged', 'is_landed', 'gear']} columns={3} actions={SWITCHES} />
      {#if snap?.data.contract}<Contract line />{/if}
      {#snippet foot()}<Location inline />{/snippet}
    </Panel>
  {:else if id === 'ship' && tall}
    <Panel title={vehicle?.name || t('panel.vehicle')} stretch>
      {#if ship}<ShieldFaces labels />{/if}
      <Meter id="hull" />
      {#if ship}<Meter id="shields" tone="info" />{/if}
      <Annunciators columns={5} />
      {#if ship}<ActionGrid items={barActions} columns={2} />{/if}
    </Panel>
  {:else if id === 'systems' && tall}
    <div class="fixed">
      <Panel title={t('panel.power')}><Flags ids={POWER_TALL} columns={3} fill actions={SWITCHES} /></Panel>
    </div>
    <Panel title={t('panel.flight_control')} stretch><Flags ids={IFCS_TALL} columns={3} stretch actions={SWITCHES} /></Panel>
  {:else if id === 'side' && tall}
    {#if hasWeapons}
      <Panel title={t('panel.weapons')} stretch>
        {#snippet aside()}<WeaponsHead />{/snippet}
        <Weapons max={!actions.on ? 8 : alert ? 2 : 3} head={false} boxed />
        <Flags ids={WEAPON_SETTINGS} columns={3} actions={SWITCHES} />
      </Panel>
    {/if}
    {#if actions.on}
      <div class={hasWeapons ? 'fixed' : 'fill'}>
        <Panel title={t('panel.actions')} stretch={!hasWeapons}>
          <ActionGrid items={tr([...(ship ? SHIP.filter((a) => !barActions.some((b) => b.name === a.name)) : []), ...SEATED])} columns={2} />
        </Panel>
      </div>
    {:else if !hasWeapons}
      <Panel title={t('panel.contract')} stretch><Contract full /></Panel>
    {/if}
  {:else if id === 'nav'}
    <Panel title={t('panel.navigation')} span={2} accent stretch>
      {#snippet aside()}
        {#if master}<Tap name="v_master_mode_cycle" watch={() => telemetry.field('master_mode')?.text}><span class="master">{fieldLabel(telemetry.def('master_mode'), 'master_mode')}: <b>{value(master.text)}</b></span></Tap>{/if}
        {#if mode}<Tap name="v_operator_mode_cycle_forward" watch={() => telemetry.snap?.sub.operator_mode}><span class="mode" title={t('pilot.seat_mode')}>{mode}</span></Tap>{/if}
      {/snippet}
      <div class="navc">
      <div class="flight">
        <Readout id="speed" size="xl" />
        <div class="cols" style:--n={3}>
          <Readout id="radar_alt" size="l" />
          <VerticalSpeed />
          <Tap name="v_ifcs_reset_gmeter_max"><Readout id="g_current" size="l" /></Tap>
        </div>
      </div>
      <Compass />
      <div class="fuel">
        {#if ship && !scm}
          <Tap name="v_toggle_qdrive_engagement" block watch={() => telemetry.snap?.sub.quantum}><QuantumBar /></Tap>
        {:else}
          <div class="box"><Meter id="h2_fuel" size="l" /></div>
        {/if}
        <div class="fuel-row">
          {#if ship && scm}<Meter id="qt_fuel" tone="info" />{:else if ship}<Meter id="h2_fuel" />{/if}
          <Meter id="boost_reserves" />
          <Flags ids={['boost_engaged', 'is_landed', 'gear']} columns={3} stretch actions={SWITCHES} />
        </div>
      </div>
      <div class="foot"><Location inline /></div>
      </div>
    </Panel>
  {:else if id === 'ship'}
    <Panel title={vehicle?.name || t('panel.vehicle')} stretch>
      {#if actions.on && !bar}
        <!-- Room for the buttons: the ring beside hull and shields. -->
        <div class="shiprow">
          {#if ship}<ShieldFaces />{/if}
          <div class="meters">
            <Meter id="hull" />
            {#if ship}<Meter id="shields" tone="info" />{/if}
          </div>
        </div>
        <Annunciators columns={5} />
        <ActionGrid items={shipActions} columns={4} />
      {:else}
        {#if ship}<ShieldFaces />{/if}
        <Meter id="hull" />
        {#if ship}<Meter id="shields" tone="info" />{/if}
        <Annunciators columns={5} />
        {#if bar && ship}<ActionGrid items={barActions} columns={2} />{/if}
      {/if}
    </Panel>
  {:else if id === 'systems' && shortBar}
    <Panel title={t('panel.systems')} stretch>
      <Flags ids={[...POWER.slice(0, 6), ...IFCS.slice(0, 6)]} columns={3} fill actions={SWITCHES} />
    </Panel>
  {:else if id === 'systems'}
    <Panel title={t('panel.power')} stretch>
      <Flags ids={POWER} columns={3} fill actions={SWITCHES} />
    </Panel>
    <Panel title={t('panel.flight_control')} stretch>
      <Flags ids={IFCS} columns={3} fill actions={SWITCHES} />
    </Panel>
  {:else if id === 'side'}
    {#if hasWeapons}
      <Panel title={t('panel.weapons')} stretch>
        <Weapons max={actions.on ? 2 : 3} />
      </Panel>
    {/if}
    {#if actions.on}
      <!-- Actions on: the rest of the ship's buttons take the contract's place on the bar. -->
      <Panel title={t('panel.actions')}>
        <ActionGrid items={tr([...(ship ? SHIP.filter((a) => !barActions.some((b) => b.name === a.name)) : []), ...SEATED])} columns={2} />
      </Panel>
    {:else}
      <Panel title={t('panel.contract')}>
        <Contract />
      </Panel>
    {/if}
  {:else if id === 'contract'}
    <Panel title={t('panel.contract')} stretch>
      <Contract full />
    </Panel>
  {:else if id === 'weapons'}
    <Panel title={t('panel.weapons')} stretch>
      <Weapons max={weaponSettings ? 5 : 8} />
      {#if weaponSettings}<Flags ids={WEAPON_SETTINGS} columns={3} actions={SWITCHES} />{/if}
    </Panel>
  {/if}
{/snippet}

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

  /* High bars. */
  .tall .nav { flex: 920 1 0; }
  .tall .ship { flex: 516 1 0; }
  .tall .systems { flex: 480 1 0; }
  .tall .side { flex: 476 1 0; }
  .fixed { flex: none; display: flex; flex-direction: column; }
  .fixed > :global(.panel) { flex: none; }
  .fill { flex: 1; min-height: 0; display: flex; }
  .fuels { gap: calc(var(--u) * 2); }
  .lead { height: calc(var(--fs) * 4.2); padding-block: 0; display: flex; flex-direction: column; justify-content: center; }
  .tall .flight { flex-wrap: nowrap; }
  .tall .flight .cols > :global(.tap) { justify-self: start; }

  /* The navigation content sizes itself by its own width, wherever the panel ends up. */
  .navc { flex: 1; display: flex; flex-direction: column; gap: var(--u); container-type: inline-size; min-height: 0; }
  .flight { margin-block: auto; display: flex; align-items: flex-end; justify-content: space-between; gap: calc(var(--u) * 3); flex-wrap: wrap; }
  .flight .cols { flex: 1 1 calc(var(--fs) * 22); max-width: calc(var(--fs) * 30); }
  .fuel { display: flex; flex-direction: column; gap: var(--u); }
  .fuel-row { display: grid; grid-template-columns: 1fr 1fr 1.5fr; gap: var(--u) calc(var(--u) * 2); align-items: center; }
  .box { padding: calc(var(--u) * 1.4) calc(var(--u) * 2); border: 1px solid var(--line); border-radius: calc(var(--radius) * 0.6); background: var(--raised); }
  .foot { margin-top: auto; padding-top: var(--u); }
  .shiprow { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(0, 0.9fr) minmax(0, 1.1fr); align-items: center; gap: calc(var(--u) * 2); }
  .shiprow :global(.shields svg) { max-height: calc(var(--fs) * 9); }
  .meters { display: flex; flex-direction: column; gap: calc(var(--u) * 1.5); }
  @container (max-width: 62em) {
    .fuel-row { grid-template-columns: 1fr 1fr; }
    .fuel-row :global(.flags) { grid-column: 1 / -1; }
  }
</style>
