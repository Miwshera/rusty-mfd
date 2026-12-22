<script lang="ts">
  import Panel from '../components/Panel.svelte';
  import Readout from '../components/Readout.svelte';
  import SlotGrid, { type Slot } from '../components/SlotGrid.svelte';
  import VitalsPanel from '../components/VitalsPanel.svelte';
  import LocationPanel from '../components/LocationPanel.svelte';
  import ContractPanel from '../components/ContractPanel.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { seatTitle } from '../lib/format';
  import { t, value } from '../lib/i18n/index.svelte';

  const actor = $derived(telemetry.snap?.data.actor);
  const mode = $derived(value(telemetry.snap?.sub.operator_mode?.replaceAll('_', ' ')) ?? t('crew.station'));
  const contract = $derived(!!telemetry.snap?.data.contract);
  const designed = $derived(['seat', 'vitals', 'location', ...(contract ? ['contract'] : [])]);
  // Monitors: the station and the vitals on top, location and contract below.
  const slots = $derived<Slot[]>([
    { wide: 7, portrait: 2, bar: 1.6 },
    { wide: 5, portrait: 1, bar: 1.1 },
    { wide: contract ? 6 : 12, portrait: 1, bar: 1.1 },
    { wide: 6, portrait: 2, bar: 1 },
  ]);
</script>

<SlotGrid screen="crew" {designed} {slots} {panel} />

<!-- The panels; which slot each one sits in is the user's arrangement (lib/layout.svelte.ts). -->
{#snippet panel(id: string)}
  {#if id === 'seat'}
    <Panel title={seatTitle(actor, t('panel.seat'))} accent stretch center>
      <div class="modebox"><div class="mode">{mode}</div></div>
      {#snippet foot()}
        <div class="cols" style:--n={3}>
          <div class="tile"><Readout id="crew_role" size="l" /></div>
          <div class="tile"><Readout id="veh_name" size="l" /></div>
          <div class="tile"><Readout id="hull" size="l" /></div>
        </div>
      {/snippet}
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
  /* The mode as large as the slot allows ("QUANTUM NAVIGATION" is long). */
  .modebox { container-type: inline-size; }
  .mode {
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
</style>
