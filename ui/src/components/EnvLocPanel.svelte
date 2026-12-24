<script lang="ts">
  // Environment, place, money and contract in one compact panel: on foot with game actions on,
  // the buttons need the room.
  import Panel from './Panel.svelte';
  import Readout from './Readout.svelte';
  import Flags from './Flags.svelte';
  import Location from './Location.svelte';
  import Contract from './Contract.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { t } from '../lib/i18n/index.svelte';

  // `location`: false when the place and the contract have a panel of their own (LocationStrip).
  let { location = true }: { location?: boolean } = $props();
  const contract = $derived(telemetry.snap?.data.contract);
</script>

{#snippet aside()}
  <Flags ids={['breathable', 'armistice_zone']} columns={2} />
{/snippet}
{#snippet foot()}
  <div class="foot">
    <Location inline />
    {#if contract}<Contract />{/if}
  </div>
{/snippet}

<Panel title={t(location ? 'panel.env_location' : 'panel.environment')} stretch center {aside} foot={location ? foot : undefined}>
  <div class="cols tiles" style:--n={4}>
    <div class="tile"><Readout id="ext_temp" size="l" /></div>
    <div class="tile"><Readout id="gravity" size="l" /></div>
    <div class="tile"><Readout id="pressure" size="l" /></div>
    <div class="tile"><Readout id="uec" label={t('location.balance')} size="l" short /></div>
  </div>
</Panel>

<style>
  :global([data-tall='true'] .aside .flags) { min-width: calc(var(--fs) * 14); grid-auto-rows: calc(var(--fs) * 2.4); }
  .tiles { gap: var(--u); }
  .foot { display: flex; flex-direction: column; gap: var(--u); }
  .foot :global(.flags) { min-width: calc(var(--fs) * 16); }
</style>
