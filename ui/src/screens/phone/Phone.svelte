<script lang="ts">
  // The app on a phone in portrait. Every situation has two pages: the main one with a few large
  // values and the buttons, which never scrolls, and "More" with everything else.
  import './phone.css';
  import type { Snippet } from 'svelte';
  import { fade } from 'svelte/transition';
  import TopLine from './TopLine.svelte';
  import PhoneNav from './PhoneNav.svelte';
  import Pilot from './Pilot.svelte';
  import OnFoot from './OnFoot.svelte';
  import Ground from './Ground.svelte';
  import Seat from './Seat.svelte';
  import Crew from './Crew.svelte';
  import Turret from './Turret.svelte';
  import Standby from './Standby.svelte';
  import Menu from '../Menu.svelte';
  import Explorer from '../Explorer.svelte';
  import Settings from '../Settings.svelte';
  import Alerts from '../../components/Alerts.svelte';
  import { nav, type ScreenId } from '../../lib/nav.svelte';
  import { telemetry } from '../../lib/telemetry.svelte';

  let {
    screen,
    pilotScreen,
    onabout,
    overlays,
  }: { screen: ScreenId; pilotScreen: string; onabout: () => void; overlays: Snippet } = $props();

  // A new situation starts on its main page.
  let before: ScreenId | undefined;
  $effect(() => {
    if (before !== undefined && before !== screen) nav.more = false;
    before = screen;
  });
  const tool = $derived(screen === 'settings' || screen === 'explorer');
  const alert = $derived(telemetry.link === 'open' && (telemetry.snap?.alerts?.length ?? 0) > 0);
</script>

<div class="phone">
  <Alerts />
  <!-- Setup and data bring a line of their own. An alert takes the place's line over. -->
  {#if !tool && !alert}<TopLine {screen} />{/if}
  <main>
    {#key `${screen}|${nav.more}`}
      <div class="screen" in:fade={{ duration: 80 }}>
        {#if screen === 'offline'}<Standby />
        {:else if screen === 'menu'}<Menu />
        {:else if screen === 'on_foot'}<OnFoot />
        {:else if screen === 'eva'}<OnFoot eva />
        {:else if screen === 'pilot' && pilotScreen === 'seat'}<Seat />
        {:else if screen === 'pilot' && pilotScreen === 'ground'}<Ground />
        {:else if screen === 'pilot'}<Pilot />
        {:else if screen === 'turret'}<Turret />
        {:else if screen === 'crew'}<Crew />
        {:else if screen === 'explorer'}<Explorer />
        {:else if screen === 'settings'}<Settings {onabout} />
        {/if}
      </div>
    {/key}
    {@render overlays()}
  </main>
  <PhoneNav {screen} />
</div>

<style>
  .phone { flex: 1; min-height: 0; display: flex; flex-direction: column; font-size: 15px; }
  main { flex: 1; min-height: 0; position: relative; padding: 8px 12px; }
  .screen { height: 100%; }
</style>
