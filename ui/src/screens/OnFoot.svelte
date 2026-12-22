<script lang="ts">
  import Panel from '../components/Panel.svelte';
  import Readout from '../components/Readout.svelte';
  import Flags from '../components/Flags.svelte';
  import SlotGrid, { type Slot } from '../components/SlotGrid.svelte';
  import VitalsPanel from '../components/VitalsPanel.svelte';
  import LocationPanel from '../components/LocationPanel.svelte';
  import ContractPanel from '../components/ContractPanel.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { t } from '../lib/i18n/index.svelte';

  let { eva = false }: { eva?: boolean } = $props();

  const contract = $derived(telemetry.snap?.data.contract);
  const designed = $derived(['vitals', 'environment', 'location', ...(contract ? ['contract'] : [])]);
  // Monitors: vitals and environment on top, location and contract below.
  const slots = $derived<Slot[]>([
    { wide: 7, portrait: 2, bar: 1.6 },
    { wide: 5, portrait: 1, bar: 1.2 },
    { wide: contract ? 6 : 12, portrait: 1, bar: 1.2 },
    { wide: 6, portrait: 2, bar: 1 },
  ]);
  // No pressure means vacuum: worth a word in the head.
  const pressure = $derived(telemetry.field('pressure'));
  const vacuum = $derived(pressure?.value !== undefined && pressure.value < 1);
</script>

<SlotGrid screen="on_foot" {designed} {slots} {panel} />

<!-- The panels; which slot each one sits in is the user's arrangement (lib/layout.svelte.ts). -->
{#snippet panel(id: string)}
  {#if id === 'vitals'}
    <VitalsPanel title={t(eva ? 'panel.eva_vitals' : 'panel.vitals')} full accent />
  {:else if id === 'environment'}
    <Panel title={t('panel.environment')} stretch center>
      {#snippet aside()}
        {#if vacuum}<span class="tag info">{t('head.vacuum')}</span>{/if}
      {/snippet}
      <div class="cols env">
        <div class="tile"><Readout id="ext_temp" size="l" /></div>
        <div class="tile"><Readout id="gravity" size="l" /></div>
        <div class="tile"><Readout id="pressure" size="l" /></div>
        <div class="tile"><Readout id="ambient_radiation" size="l" /></div>
      </div>
      {#snippet foot()}
        <Flags ids={['breathable', 'armistice_zone']} columns={2} />
      {/snippet}
    </Panel>
  {:else if id === 'location'}
    <LocationPanel balance />
  {:else if id === 'contract' && contract}
    <ContractPanel />
  {/if}
{/snippet}

<style>
  .env { gap: var(--u); }
</style>
