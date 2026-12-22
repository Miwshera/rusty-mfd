<script lang="ts">
  import Panel from '../components/Panel.svelte';
  import Readout from '../components/Readout.svelte';
  import Meter from '../components/Meter.svelte';
  import Location from '../components/Location.svelte';
  import Contract from '../components/Contract.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { Arranger, layout } from '../lib/layout.svelte';
  import { seatTitle } from '../lib/format';
  import { t, value } from '../lib/i18n/index.svelte';

  const actor = $derived(telemetry.snap?.data.actor);
  const mode = $derived(value(telemetry.snap?.sub.operator_mode?.replaceAll('_', ' ')) ?? t('crew.station'));

  const designed = $derived(['seat', 'vitals', 'location', 'contract']);
  const order = $derived(layout.order('crew', designed));
  const arr = new Arranger('crew', () => order);
</script>

<div class="panels">
  {#each order as id, i (id)}
    <div
      class={['cell', { picked: arr.from === i, over: arr.from !== null && arr.over === i && arr.over !== arr.from }]}
      data-slot={i}
      role="group"
      onpointerdown={(e) => arr.down(e, i)}
    >
      {@render panel(id)}
    </div>
  {/each}
</div>

<!-- The panels; their order is the user's arrangement (lib/layout.svelte.ts). -->
{#snippet panel(id: string)}
  {#if id === 'seat'}
    <Panel title={seatTitle(actor, t('panel.seat'))} span={2} accent>
      <div class="mode">{mode}</div>
      <div class="cols" style:--n={3}>
        <Readout id="crew_role" />
        <Readout id="veh_name" />
        <Readout id="hull" />
      </div>
    </Panel>
  {:else if id === 'vitals'}
    <Panel title={t('panel.vitals')}>
      <Meter id="health" />
      <Meter id="oxygen" />
      <Readout id="heart_rate" />
    </Panel>
  {:else if id === 'location'}
    <Panel title={t('panel.location')}>
      <Location />
    </Panel>
  {:else if id === 'contract'}
    <Panel title={t('panel.contract')}>
      <Contract />
    </Panel>
  {/if}
{/snippet}

<style>
  /* A slot is only a marker for arranging: the panel inside is the grid item. */
  .cell { display: contents; }
  .mode { font-size: var(--fs-xxl); font-weight: 700; color: var(--accent); letter-spacing: 0.04em; line-height: 1; }
</style>
