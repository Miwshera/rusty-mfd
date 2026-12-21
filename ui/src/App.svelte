<script lang="ts">
  import { fade } from 'svelte/transition';
  import Rail from './components/Rail.svelte';
  import Offline from './screens/Offline.svelte';
  import Menu from './screens/Menu.svelte';
  import OnFoot from './screens/OnFoot.svelte';
  import Pilot from './screens/Pilot.svelte';
  import Turret from './screens/Turret.svelte';
  import Crew from './screens/Crew.svelte';
  import Explorer from './screens/Explorer.svelte';
  import Settings from './screens/Settings.svelte';
  import { telemetry } from './lib/telemetry.svelte';
  import { nav, screenFor } from './lib/nav.svelte';
  import { applyProfile, canvasFor } from './lib/profile.svelte';
  import Alerts from './components/Alerts.svelte';
  import UpdateBanner from './components/UpdateBanner.svelte';
  import { display } from './lib/profile.svelte';
  import { rail, railPosition } from './lib/rail.svelte';

  telemetry.start();

  const profile = $derived(telemetry.hello?.profile);
  const canvas = $derived(profile ? canvasFor(profile) : null);
  $effect(() => {
    if (profile && canvas) applyProfile(profile, canvas);
  });

  const auto = $derived(
    telemetry.link === 'open' ? screenFor(telemetry.snap?.context, telemetry.snap?.sub) : 'offline',
  );
  const screen = $derived(nav.pinned ?? auto);
  const scale = $derived(canvas?.scale ?? 1);
  const railAt = $derived(railPosition(rail.setting, display.layout));
</script>

<div class="viewport">
  <div class="stage rail-{railAt}" style:transform="scale({scale})">
    <Rail position={railAt} />
    <main>
      {#key screen}
        <div class="screen" in:fade={{ duration: 120 }}>
          {#if screen === 'offline'}<Offline />
          {:else if screen === 'menu'}<Menu />
          {:else if screen === 'on_foot'}<OnFoot />
          {:else if screen === 'eva'}<OnFoot eva />
          {:else if screen === 'pilot'}<Pilot />
          {:else if screen === 'turret'}<Turret />
          {:else if screen === 'crew'}<Crew />
          {:else if screen === 'explorer'}<Explorer />
          {:else if screen === 'settings'}<Settings />
          {/if}
        </div>
      {/key}
      <UpdateBanner />
      <Alerts />
    </main>
  </div>
</div>

<style>
  .viewport {
    position: fixed;
    inset: 0;
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  .stage {
    width: var(--w, 100vw);
    height: var(--h, 100vh);
    flex: none;
    display: flex;
    background: var(--bg);
    transform-origin: center;
    overflow: hidden;
  }
  .rail-right { flex-direction: row-reverse; }
  .rail-top { flex-direction: column; }
  .rail-bottom { flex-direction: column-reverse; }
  main { flex: 1; min-width: 0; min-height: 0; padding: var(--gap); display: grid; position: relative; }
  .screen { grid-area: 1 / 1; min-height: 0; min-width: 0; }
</style>
