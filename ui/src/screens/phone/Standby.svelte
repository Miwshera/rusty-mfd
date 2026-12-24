<script lang="ts">
  // The game is closed: the time and the launcher; the weather on the second page.
  import ClockPanel from '../../components/ClockPanel.svelte';
  import StandbyLink, { SHORT_PHONE } from '../../components/StandbyLink.svelte';
  import Panel from '../../components/Panel.svelte';
  import RsiServices from '../../components/RsiServices.svelte';
  import WeatherPanel from '../../components/WeatherPanel.svelte';
  import { nav } from '../../lib/nav.svelte';
  import { display } from '../../lib/profile.svelte';
  import { standby } from '../../lib/standby.svelte';
  import { telemetry } from '../../lib/telemetry.svelte';

  $effect(() => {
    if (telemetry.link === 'open') return standby.watch();
  });
</script>

{#if nav.more && telemetry.link === 'open'}<div class="p-more"><WeatherPanel />{#if !display.wide && display.height < SHORT_PHONE}<Panel><RsiServices /></Panel>{/if}</div>
{:else if display.wide}
  <div class={['w-main', 'side', { locked: telemetry.link === 'unauthorized' }]}>
    {#if telemetry.link !== 'unauthorized'}
      <div class="w-side"><ClockPanel />{#if telemetry.link === 'open' && standby.rsi?.show && (standby.rsi.report || standby.rsi.failed)}<Panel stretch center><RsiServices /></Panel>{/if}</div>
    {/if}
    <StandbyLink />
  </div>
{:else}
  <div class="p-main standby">
    {#if telemetry.link !== 'unauthorized'}<ClockPanel />{/if}
    <StandbyLink />
  </div>
{/if}

<style>
  .standby > :global(.panel:last-child) { flex: 1 0 auto; }
  .side { grid-template-columns: minmax(0, 0.8fr) minmax(0, 1fr); }
  .side > :global(.panel) { min-height: 0; overflow-y: auto; }
  .side .w-side > :global(.panel:last-child) { flex: 1; }
  .side .w-side > :global(.panel:first-child:not(:last-child)) { flex: none; }
  .locked { grid-template-columns: minmax(0, 1fr); }
</style>
