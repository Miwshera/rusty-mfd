<script lang="ts">
  // Where the player is, large, with the jurisdiction in the head; `balance` adds the money.
  import Panel from './Panel.svelte';
  import Location from './Location.svelte';
  import Readout from './Readout.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { t } from '../lib/i18n/index.svelte';

  let { balance = false }: { balance?: boolean } = $props();
  const jurisdiction = $derived(telemetry.snap?.data.actor?.jurisdiction);
</script>

{#snippet chip()}
  {#if jurisdiction}<span class="chip">{jurisdiction}</span>{/if}
{/snippet}
{#snippet money()}
  <div class="row"><Readout id="uec" label={t('location.balance')} size="l" short /></div>
{/snippet}

<Panel title={t('panel.location')} stretch center aside={chip} foot={balance ? money : undefined}>
  <Location big jurisdiction={false} />
</Panel>

<style>
  .chip {
    font-size: calc(var(--fs) * 1.1);
    font-weight: 500;
    padding: 0.15em 0.6em;
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.6);
    background: var(--raised);
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 100%;
  }
  :global([data-tall='true']) .chip { font-size: var(--fs-m); }
  .row :global(.readout) { flex-direction: row; align-items: baseline; justify-content: space-between; }
</style>
