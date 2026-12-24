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

{#if nav.more && telemetry.link === 'open'}<div class="p-more"><WeatherPanel />{#if display.height < SHORT_PHONE}<Panel><RsiServices /></Panel>{/if}</div>
{:else}
  <div class="p-main standby">
    {#if telemetry.link !== 'unauthorized'}<ClockPanel />{/if}
    <StandbyLink />
  </div>
{/if}

<style>
  .standby > :global(.panel:last-child) { flex: 1 0 auto; }
</style>
