<script lang="ts">
  // Flying a ship.
  import Flags from '../../components/Flags.svelte';
  import Meter from '../../components/Meter.svelte';
  import Panel from '../../components/Panel.svelte';
  import Readout from '../../components/Readout.svelte';
  import ShieldFaces from '../../components/ShieldFaces.svelte';
  import VerticalSpeed from '../../components/VerticalSpeed.svelte';
  import { actions } from '../../lib/actions.svelte';
  import { MODES, SEATED, SHIP } from '../../lib/actionlists';
  import { planetBelow, shortSpeed } from '../../lib/format';
  import { fieldLabel, t, value } from '../../lib/i18n/index.svelte';
  import { nav } from '../../lib/nav.svelte';
  import { telemetry } from '../../lib/telemetry.svelte';
  import { display } from '../../lib/profile.svelte';
  import Controls, { type Control } from './Controls.svelte';
  import Extras from './Extras.svelte';
  import Quantum from './Quantum.svelte';
  import WeaponsBox from './WeaponsBox.svelte';

  const snap = $derived(telemetry.snap);
  const ship = $derived(snap?.context.kind === 'pilot' && snap.context.vehicle === 'ship');
  const action = (name: string): Control => ({ action: [...SHIP, ...SEATED].find((a) => a.name === name)! });
  const master = () => telemetry.field('master_mode')?.text;
  const seat = () => telemetry.snap?.sub.operator_mode;

  // The button's own short word for a mode: "QUANTUM NAVIGATION" is too long for a tile.
  const seatText = $derived.by(() => {
    const known = MODES.find((m) => m.mode === seat());
    return known ? t(known.label) : (value(seat()?.replaceAll('_', ' ')) ?? '—');
  });
  // Four digits before the point: smaller, so the figure stays clear of the shields.
  const fit = $derived(Math.min(1, 5 / (shortSpeed(telemetry.field('speed')) ?? telemetry.text('speed')).split(' ')[0].length));
  const main = $derived<Control[]>([
    { lamp: 'gear' }, action('v_atc_request'), action('v_flightready'),
    { lamp: 'lights' },
    { cycle: 'v_master_mode_cycle', label: fieldLabel(telemetry.def('master_mode'), 'master_mode'), text: value(master()) ?? '—', watch: master },
    { cycle: 'v_operator_mode_cycle_forward', label: t('panel.seat'), text: seatText, watch: seat },
    { lamp: 'pwr_engines' }, { lamp: 'pwr_shields' }, { lamp: 'pwr_weapons' },
    { lamp: 'ifcs_coupled' }, { lamp: 'ifcs_speed_limiter' }, action('v_invoke_ping'),
    action('v_scanning_trigger_scan'), action('v_target_hail'), action('mobiglas'),
  ]);
  const quantum: Control = { action: { name: 'v_toggle_qdrive_engagement', label: 'act.quantum_drive', icon: 'rocket' } };
  // On its side four rows of four: one place more, for the quantum drive.
  const wide = $derived<Control[]>([main[0], main[1], main[2], main[3], main[4], main[5], quantum, main[14], main[6], main[7], main[8], main[10], main[9], main[11], main[12], main[13]]);
  const more = $derived<Control[]>([
    action('v_toggle_docking_request'), action('v_ifcs_reset_gmeter_max'), action('v_starmap'),
    ...(display.wide ? [] : [quantum]),
  ]);
  const heading = $derived(planetBelow(snap));
</script>

{#snippet bars()}
  {#if ship && snap?.sub.quantum}<Quantum />
  {:else}
    <Meter id="hull" size="xl" />
    <Meter id="h2_fuel" size="xl" />
    {#if ship}<Meter id="qt_fuel" size="xl" tone="info" />{/if}
  {/if}
{/snippet}

{#if !nav.more && display.wide}
  <div class="w-main">
    <section class="w-vals">
      <div class="w-stack">
        <div class="w-box speed" style:--fit={fit}><Readout id="speed" size="xl" /></div>
        {#if ship}<div class="w-box w-fill w-ring"><ShieldFaces labels /></div>{/if}
        <div class={['w-box', 'w-bars', 'three', { 'w-fill': !ship }]}>{@render bars()}</div>
      </div>
    </section>
    <div class="w-side"><Controls items={wide} columns={4} /></div>
  </div>
{:else if !nav.more}
  <div class="p-main">
    <section class="p-values" style:--min="134px">
      <div class={['two', { ship }]}>
        <div class="left" style:--fit={fit}>
          <Readout id="speed" size="xl" />
          <div class="bars">{@render bars()}</div>
        </div>
        {#if ship}<ShieldFaces labels />{/if}
      </div>
    </section>
    <Controls items={main} />
  </div>
{:else}
  <div class="p-more"><div class="p-cols">
    <Panel title={t('panel.navigation')}>
      <div class="p-pairs">
        <Readout id="radar_alt" size="l" />
        <VerticalSpeed />
        {#if heading}<Readout id="heading" size="l" />{/if}
        <Readout id="g_current" size="l" />
      </div>
      <Meter id="boost_reserves" size="xl" />
      <Controls columns={2} items={[{ lamp: 'ifcs_g_safe' }, { lamp: 'ifcs_esp' }, { lamp: 'ifcs_gravity_comp' }, { lamp: 'doors_lock' }]} />
      {#if actions.on && ship}<Controls columns={display.wide ? 3 : 2} items={more} />{/if}
    </Panel>
    <WeaponsBox countermeasures />
    <Extras warnings />
    <Panel title={t('panel.systems')}>
      <Flags ids={['pwr_plants', 'pwr_coolers', 'pwr_life_support', 'pwr_sensors', 'pwr_shield_emitters', 'pwr_gravity_gen', 'ifcs_prox_assist', 'ifcs_cruise', 'boost_engaged', 'is_landed']} columns={3} />
    </Panel>
  </div></div>
{/if}

<style>
  .two { height: 100%; display: grid; grid-template-columns: minmax(0, 1fr); align-items: center; gap: 8px; }
  .two.ship { --ring: clamp(58px, min(24cqw, 45cqh), 120px); grid-template-columns: minmax(0, 0.9fr) minmax(0, 1.1fr); }
  /* Taller phones: larger figures and more air, in the same places. */
  .left { --big: calc(clamp(48px, 17cqh, 15cqw) * var(--fit)); --value: clamp(28px, 10cqh, 34px); display: flex; flex-direction: column; gap: clamp(3px, 5cqh - 7px, 24px); min-width: 0; }
  .bars { display: flex; flex-direction: column; gap: clamp(3px, 4cqh - 5px, 18px); min-height: calc(3 * (var(--value) + 8px) + 2 * clamp(3px, 4cqh - 5px, 18px)); }
  /* Low windows (a browser with its bars): smaller figures, so that every button stays in view. */
  @container (max-height: 180px) {
    .left { --big: calc(32px * var(--fit)); --value: 20px; gap: 2px; }
    /* The unit says what it is. */
    .left :global(.readout .label) { display: none; }
    .bars { gap: 2px; min-height: 0; }
    .two.ship { --ring: 58px; }
  }
  /* On its side: label and figure in one line. */
  .speed { --big: calc(clamp(34px, 15cqh, 56px) * var(--fit)); padding: 2px 10px; }
  .speed :global(.readout) { flex-direction: row; align-items: baseline; justify-content: space-between; gap: 6px; }
  @container (max-width: 240px) { .speed :global(.readout .label) { display: none; } }
  /* The jump takes the place of the bars: the same height, so the ship above does not move. */
  .three { min-height: calc(3 * (var(--value) + 9px) + 2 * clamp(2px, 1.6cqh, 8px) + 12px); }
</style>
