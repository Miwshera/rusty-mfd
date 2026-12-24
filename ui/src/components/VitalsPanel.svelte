<script lang="ts">
  // The player's vitals. `full`: all four bars with heart rate, body temperature and
  // intoxication underneath (on foot); otherwise health, oxygen and heart rate (in a seat). High
  // bars and tablets show hunger and thirst in a seat too, instead of the heart rate.
  import Panel from './Panel.svelte';
  import Meter from './Meter.svelte';
  import Readout from './Readout.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { display } from '../lib/profile.svelte';
  import { t } from '../lib/i18n/index.svelte';

  let { title, full = false, accent = false }: { title: string; full?: boolean; accent?: boolean } = $props();

  const four = $derived(display.tall || display.tablet);

  // The head says what the oxygen alerts say (lib alerts.rs): breathing from the suit, or low.
  const alerts = $derived(telemetry.snap?.alerts ?? []);
  const o2 = $derived(
    alerts.some((a) => a.id === 'oxygen_low') ? 'crit' : alerts.some((a) => a.id === 'unbreathable') ? 'warn' : alerts.some((a) => a.id === 'thin_air') ? 'thin' : null,
  );
</script>

{#snippet details()}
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

<Panel {title} {accent} stretch center foot={full || !four ? details : undefined}>
  {#snippet aside()}
    {#if o2 === 'crit'}<span class="tag crit">{t('head.o2_critical')}</span>
    {:else if o2 === 'warn'}<span class="tag warn">{t('head.suit_supply')}</span>
    {:else if o2 === 'thin'}<span class="tag warn">{t('alert.thin_air.title')}</span>{/if}
  {/snippet}
  {#if full || four}
    <div class={['cols', 'bars', { alone: !full }]}>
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
</Panel>

<style>
  .bars { display: grid; gap: calc(var(--u) * 2.5) calc(var(--u) * 2); }
  .row :global(.readout) { flex-direction: row; align-items: baseline; justify-content: space-between; }
  :global([data-tablet='true']) .tile { padding: 0; border: 0; background: none; }
  /* Tablets: one below the other where the panel is high, and larger. */
  @container slot (min-height: 315px) {
    :global([data-tablet='true']) .bars { flex: 1; grid-template-columns: minmax(0, 1fr); align-content: space-evenly; }
  }
  @container slot (min-height: 230px) {
    :global([data-tablet='true']) .alone { flex: 1; grid-template-columns: minmax(0, 1fr); align-content: space-evenly; }
  }
</style>
