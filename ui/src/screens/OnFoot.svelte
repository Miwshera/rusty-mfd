<script lang="ts">
  import Panel from '../components/Panel.svelte';
  import Meter from '../components/Meter.svelte';
  import Readout from '../components/Readout.svelte';
  import Flags from '../components/Flags.svelte';
  import Location from '../components/Location.svelte';
  import Contract from '../components/Contract.svelte';

  import { telemetry } from '../lib/telemetry.svelte';
  import { Arranger, layout } from '../lib/layout.svelte';
  import { t } from '../lib/i18n/index.svelte';

  let { eva = false }: { eva?: boolean } = $props();
  const contract = $derived(telemetry.snap?.data.contract);

  const designed = $derived(['vitals', 'environment', 'location', ...(contract ? ['contract'] : [])]);
  const order = $derived(layout.order('on_foot', designed));
  const arr = new Arranger('on_foot', () => order);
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
  {#if id === 'vitals'}
    <Panel title={t(eva ? 'panel.eva_vitals' : 'panel.vitals')} span={2}>
      <div class="cols">
        <Meter id="health" />
        <Meter id="oxygen" />
        <Meter id="hunger" />
        <Meter id="thirst" />
      </div>
      <div class="cols" style:--n={3}>
        <Readout id="heart_rate" size="l" />
        <Readout id="body_temp" size="l" />
        <Readout id="intoxication" size="l" />
      </div>
    </Panel>
  {:else if id === 'environment'}
    <Panel title={t('panel.environment')}>
      <div class="cols">
        <Readout id="ext_temp" />
        <Readout id="gravity" />
        <Readout id="pressure" />
        <Readout id="ambient_radiation" />
      </div>
      <Flags ids={['breathable', 'armistice_zone']} columns={2} />
    </Panel>
  {:else if id === 'location'}
    <Panel title={t('panel.location')}>
      <Location />
      <Readout id="uec" size="l" />
    </Panel>
  {:else if id === 'contract'}
    {#if contract}
      <Panel title={t('panel.contract')}>
        <Contract />
      </Panel>
    {/if}
  {/if}
{/snippet}

<style>
  /* A slot is only a marker for arranging: the panel inside is the grid item. */
  .cell { display: contents; }
</style>
