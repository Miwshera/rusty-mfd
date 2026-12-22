<script lang="ts">
  // The player's vitals. `full`: all four bars with heart rate, body temperature and
  // intoxication underneath (on foot); otherwise health, oxygen and heart rate (in a seat).
  import Panel from './Panel.svelte';
  import Meter from './Meter.svelte';
  import Readout from './Readout.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { t } from '../lib/i18n/index.svelte';

  let { title, full = false, accent = false }: { title: string; full?: boolean; accent?: boolean } = $props();

  // The head says what the oxygen alerts say (lib alerts.rs): breathing from the suit, or low.
  const alerts = $derived(telemetry.snap?.alerts ?? []);
  const o2 = $derived(
    alerts.some((a) => a.id === 'oxygen_low') ? 'crit' : alerts.some((a) => a.id === 'unbreathable') ? 'warn' : alerts.some((a) => a.id === 'thin_air') ? 'thin' : null,
  );
</script>

<Panel {title} {accent} stretch center>
  {#snippet aside()}
    {#if o2 === 'crit'}<span class="tag crit">{t('head.o2_critical')}</span>
    {:else if o2 === 'warn'}<span class="tag warn">{t('head.suit_supply')}</span>
    {:else if o2 === 'thin'}<span class="tag warn">{t('alert.thin_air.title')}</span>{/if}
  {/snippet}
  {#if full}
    <div class="cols bars">
      <Meter id="health" size="xl" />
      <Meter id="oxygen" size="xl" />
      <Meter id="hunger" size="xl" />
      <Meter id="thirst" size="xl" />
    </div>
  {:else}
    <div class="bars">
      <Meter id="health" size="xl" />
      <Meter id="oxygen" size="xl" />
    </div>
  {/if}
  {#snippet foot()}
    {#if full}
      <div class="cols" style:--n={3}>
        <div class="tile"><Readout id="heart_rate" size="l" /></div>
        <div class="tile"><Readout id="body_temp" size="l" /></div>
        <div class="tile"><Readout id="intoxication" size="l" /></div>
      </div>
    {:else}
      <div class="row"><Readout id="heart_rate" size="l" /></div>
    {/if}
  {/snippet}
</Panel>

<style>
  .bars { display: grid; gap: calc(var(--u) * 2.5) calc(var(--u) * 2); }
  .row :global(.readout) { flex-direction: row; align-items: baseline; justify-content: space-between; }
</style>
