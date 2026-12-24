<script lang="ts">
  // The app on a phone. Every situation has two pages: the main one with a few large values and
  // the buttons, which never scrolls, and "More" with everything else. Upright, the values stand
  // above the buttons; on its side (`display.wide`) they stand beside each other.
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
  import { actions } from '../../lib/actions.svelte';
  import { nav, type ScreenId } from '../../lib/nav.svelte';
  import { display } from '../../lib/profile.svelte';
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

  const main = $derived(!tool && !nav.more && screen !== 'offline' && screen !== 'menu');
  // On its side, pages with buttons keep the place in the column of the values, so nothing at
  // the top ever moves a button.
  const alone = $derived(screen === 'eva' || (!actions.on && (screen === 'on_foot' || (screen === 'pilot' && pilotScreen === 'seat'))));
  const column = $derived(display.wide && main && !alone);
  let top = $state(0);
</script>

<div class={['phone', { wide: display.wide }]}>
  <PhoneNav {screen} />
  <div class="body" style:--top="{top}px">
    <div class={['top', { column }]} bind:offsetHeight={top}>
      <Alerts />
      <!-- Setup and data bring a line of their own. An alert takes the place's line over. -->
      {#if !alert && (display.wide ? main : !tool)}<TopLine {screen} />{/if}
    </div>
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
  </div>
</div>

<style>
  .phone { flex: 1; min-height: 0; display: flex; flex-direction: column-reverse; font-size: 15px; }
  .body { flex: 1; min-width: 0; min-height: 0; display: flex; flex-direction: column; }
  .top { flex: none; }
  main { flex: 1; min-height: 0; position: relative; padding: 8px 12px; }
  .screen { height: 100%; }

  .wide { flex-direction: row; }
  .wide .body { position: relative; container-type: inline-size; --vals: clamp(190px, calc(54cqw - 108px), 330px); }
  .wide main { padding: 8px; }
  .wide .top { container-type: inline-size; margin: 8px 8px 0; border-radius: 10px; overflow: hidden; }
  .wide .top:not(:has(*)) { display: none; }
  .wide .column { position: absolute; z-index: 1; top: 8px; left: 8px; width: var(--vals); margin: 0; }
  .wide .top :global(header) { border: 1px solid var(--line); border-radius: 10px; }
</style>
