<script lang="ts">
  // Standby: no telemetry (yet). The state of the connection, the weather and the time.
  import SlotGrid, { type Slot } from '../components/SlotGrid.svelte';
  import StandbyLink from '../components/StandbyLink.svelte';
  import WeatherPanel from '../components/WeatherPanel.svelte';
  import ClockPanel from '../components/ClockPanel.svelte';
  import { display } from '../lib/profile.svelte';
  import { standby } from '../lib/standby.svelte';
  import { telemetry } from '../lib/telemetry.svelte';

  // Without the token this device gets no data at all: only the message.
  const locked = $derived(telemetry.link === 'unauthorized');
  $effect(() => {
    if (telemetry.link === 'open') return standby.watch();
  });

  // Monitors: the clock above the weather, right of the connection. Else one after another.
  const wide = $derived(display.layout === 'wide');
  const designed = $derived(wide ? ['link', 'clock', 'weather'] : ['link', 'weather', 'clock']);
  const slots = $derived<Slot[]>(
    wide
      ? [
          { wide: 7, rows: 3, bar: 1 },
          { wide: 5, bar: 1 },
          { wide: 5, rows: 2, bar: 1 },
        ]
      : [
          { wide: 7, bar: 2.5 },
          { wide: 5, bar: 2.5 },
          { wide: 5, bar: 1 },
        ],
  );
</script>

{#if locked}
  <div class="locked"><StandbyLink /></div>
{:else}
  <SlotGrid screen="offline" {designed} {slots} {panel} />
{/if}

{#snippet panel(id: string)}
  {#if id === 'link'}<StandbyLink />
  {:else if id === 'weather'}<WeatherPanel />
  {:else if id === 'clock'}<ClockPanel />{/if}
{/snippet}

<style>
  .locked { height: 100%; display: flex; flex-direction: column; font-size: var(--fs); }
  .locked > :global(.panel) { flex: 1; }
</style>
