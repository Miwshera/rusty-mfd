<script lang="ts">
  import { fade } from 'svelte/transition';
  import Rail from './components/Rail.svelte';
  import Offline from './screens/Offline.svelte';
  import Menu from './screens/Menu.svelte';
  import OnFoot from './screens/OnFoot.svelte';
  import Pilot from './screens/Pilot.svelte';
  import Turret from './screens/Turret.svelte';
  import Crew from './screens/Crew.svelte';
  import Ground from './screens/Ground.svelte';
  import Seat from './screens/Seat.svelte';
  import Explorer from './screens/Explorer.svelte';
  import Settings from './screens/Settings.svelte';
  import { telemetry } from './lib/telemetry.svelte';
  import { nav, screenFor } from './lib/nav.svelte';
  import { applyProfile, canvasFor } from './lib/profile.svelte';
  import Alerts from './components/Alerts.svelte';
  import UpdateBanner from './components/UpdateBanner.svelte';
  import ActionHint from './components/ActionHint.svelte';
  import { actions } from './lib/actions.svelte';
  import { api } from './lib/api';
  import { inAppWindow } from './lib/params';
  import { display } from './lib/profile.svelte';
  import { fullscreen } from './lib/fullscreen.svelte';
  import { rail, railPosition } from './lib/rail.svelte';
  import { arrangeable, layout, pilotVariant } from './lib/layout.svelte';
  import { t } from './lib/i18n/index.svelte';
  import CloseDialog from './components/CloseDialog.svelte';
  import About from './components/About.svelte';
  import DebugStrip from './components/DebugStrip.svelte';
  import { debugBar } from './lib/debugbar.svelte';
  import Phone from './screens/phone/Phone.svelte';
  import Tablet from './screens/tablet/Tablet.svelte';
  import { awake } from './lib/awake.svelte';

  telemetry.start();
  actions.start();
  fullscreen.start();

  // F11 in the app window: borderless fullscreen on and off (also in Setup › Display).
  async function onkeydown(e: KeyboardEvent) {
    if (e.key !== 'F11' || !inAppWindow) return;
    e.preventDefault();
    try {
      const info = await api.info();
      if (info.window) await api.windowFullscreen(!info.window.fullscreen);
    } catch {
      /* not the app window, or the server is gone */
    }
  }

  // Only while there is something to see: in standby the screen may go dark.
  $effect(() => {
    awake.want(awake.available && awake.setting && telemetry.link === 'open' && telemetry.snap?.status.state === 'connected');
  });

  // The tray menu speaks the language of this window.
  $effect(() => {
    if (inAppWindow) api.windowAction({ action: 'labels', show: t('tray.show'), quit: t('tray.quit') }).catch(() => {});
  });

  const profile = $derived(telemetry.hello?.profile);
  const canvas = $derived(profile ? canvasFor(profile) : null);
  $effect(() => {
    if (profile && canvas) applyProfile(profile, canvas);
  });

  const auto = $derived(
    telemetry.link === 'open' ? screenFor(telemetry.snap?.context, telemetry.snap?.sub) : 'offline',
  );
  const screen = $derived(nav.pinned ?? auto);
  // Standby has no game to send debug statistics. Elsewhere the strip stays and says when they are missing.
  const debugAt = $derived(screen === 'offline' ? 'off' : debugBar.setting);
  // Taps leave the focus with the game, except on Setup and on the filter of the data screen:
  // there one can type.
  let inField = $state(false);
  const onTap = $derived(screen === 'explorer');
  const typing = $derived(screen === 'settings' || (onTap && inField));
  $effect(() => {
    if (inAppWindow) api.windowAction({ action: 'keyboard', wanted: typing, on_tap: onTap }).catch(() => {});
  });
  $effect(() => {
    if (!onTap) inField = false;
  });
  const isField = (t: EventTarget | null) => t instanceof HTMLInputElement && t.type !== 'checkbox';
  function onpointerdown(e: PointerEvent) {
    inField = isField(e.target);
  }
  function onfocusout(e: FocusEvent) {
    inField = false;
    // Else the field would get the keyboard again with the next tap anywhere in the window.
    if (onTap && isField(e.target)) (e.target as HTMLInputElement).blur();
  }
  const scale = $derived(canvas?.scale ?? 1);
  const railAt = $derived(railPosition(rail.setting, display.layout, display.tablet));
  // Which pilot screen: some vehicles send no vehicle data (Seat), ground and hover vehicles get
  // their own (Ground), the rest fly (Pilot).
  const pilotScreen = $derived(pilotVariant(telemetry.snap));
  // Panels can be arranged on the game screens; the arrangement belongs to the profile.
  const canArrange = $derived(telemetry.link === 'unauthorized' || display.phone ? null : arrangeable(screen, pilotScreen));
  let aboutOpen = $state(false);
  $effect(() => {
    // Tablets have panels of their own, so an arrangement of theirs, whatever the profile.
    if (profile) layout.load(display.tablet ? 'tablet-portrait' : profile.id);
  });
  $effect(() => {
    document.documentElement.dataset.editing = String(layout.editing);
  });
  // Leaving the screen ends editing (and saves).
  $effect(() => {
    if (!canArrange && layout.editing) layout.done();
  });
</script>

<svelte:window {onkeydown} {onpointerdown} {onfocusout} />

<div class="viewport">
  <div class="stage" style:transform="translate(-50%, -50%) scale({scale})">
    {#if debugAt === 'top'}<DebugStrip />{/if}
    {#if display.phone}
      <Phone {screen} {pilotScreen} onabout={() => (aboutOpen = true)}>
        {#snippet overlays()}<UpdateBanner /><ActionHint />{/snippet}
      </Phone>
    {:else}
    <div class="frame rail-{railAt}">
      <Rail position={railAt} canArrange={!!canArrange} onabout={() => (aboutOpen = true)} />
      <main>
        {#if layout.editing && canArrange}
          <div class="editbar">
            <span>{t('layout.hint')}</span>
            <button onclick={() => layout.reset(canArrange)}>{t('layout.reset')}</button>
            <button class="primary" onclick={() => layout.done()}>{t('layout.done')}</button>
          </div>
        {/if}
        {#key screen}
          <div class="screen" in:fade={{ duration: 120 }}>
            {#if display.tablet && canArrange}<Tablet screen={canArrange} eva={screen === 'eva'} />
            {:else if screen === 'offline'}<Offline />
            {:else if screen === 'menu'}<Menu />
            {:else if screen === 'on_foot'}<OnFoot />
            {:else if screen === 'eva'}<OnFoot eva />
            {:else if screen === 'pilot' && pilotScreen === 'seat'}<Seat />
            {:else if screen === 'pilot' && pilotScreen === 'ground'}<Ground />
            {:else if screen === 'pilot'}<Pilot />
            {:else if screen === 'turret'}<Turret />
            {:else if screen === 'crew'}<Crew />
            {:else if screen === 'explorer'}<Explorer />
            {:else if screen === 'settings'}<Settings />
            {/if}
          </div>
        {/key}
        <UpdateBanner />
        <ActionHint />
        <!-- Tablets show it in the column of the values, so that it moves no button. -->
        {#if !(display.tablet && canArrange)}<Alerts />{/if}
      </main>
    </div>
    {/if}
    {#if debugAt === 'bottom'}<DebugStrip />{/if}
  </div>
</div>
{#if inAppWindow}<CloseDialog />{/if}
<About bind:open={aboutOpen} version={telemetry.hello?.version ?? ''} />

<style>
  .viewport {
    position: fixed;
    inset: 0;
    overflow: hidden;
  }
  /* Centred on the window, then scaled about its own middle: a fixed profile larger than the
     window (2560×720 in a laptop's browser) shrinks into view instead of sliding off the right. */
  .stage {
    position: absolute;
    left: 50%;
    top: 50%;
    width: var(--w, 100vw);
    height: var(--h, 100vh);
    display: flex;
    flex-direction: column;
    background: var(--bg);
    transform-origin: center;
    overflow: hidden;
  }
  /* The rail and the screen; the debug strip, when on, runs across above or below both. */
  .frame { flex: 1; min-height: 0; display: flex; }
  .stage > :global(.strip:first-child) { border-bottom: 1px solid var(--line); }
  .stage > :global(.strip:last-child) { border-top: 1px solid var(--line); }
  .rail-right { flex-direction: row-reverse; }
  .rail-top { flex-direction: column; }
  .rail-bottom { flex-direction: column-reverse; }
  /* Row 1 holds the alerts when there are any (collapsed otherwise), so they never hide panels. */
  main {
    flex: 1;
    min-width: 0;
    min-height: 0;
    padding: var(--gap);
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr);
    position: relative;
  }
  .screen { grid-area: 2 / 1; min-height: 0; min-width: 0; }
  /* Edit mode: a slim bar over the bottom edge, clear of the panel titles. */
  .editbar {
    position: absolute;
    z-index: 5;
    bottom: calc(var(--gap) * 0.5);
    left: 50%;
    transform: translateX(-50%);
    display: flex;
    align-items: center;
    gap: var(--u);
    padding: calc(var(--u) * 0.6) calc(var(--u) * 0.6) calc(var(--u) * 0.6) calc(var(--u) * 2);
    background: var(--raised);
    border: 1px solid color-mix(in srgb, var(--accent) 55%, var(--line));
    border-radius: var(--radius);
    box-shadow: 0 4px 18px rgb(0 0 0 / 0.5);
    font-size: var(--fs-s);
    white-space: nowrap;
  }
  .editbar span { margin-right: var(--u); color: var(--text); }
  .editbar button {
    min-height: calc(var(--hit) * 0.8);
    padding: 0 calc(var(--u) * 2);
    font-family: var(--font-display);
    font-size: var(--fs-m);
    font-weight: 600;
    letter-spacing: 0.06em;
    color: var(--text);
    background: var(--track);
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.7);
    cursor: pointer;
  }
  .editbar .primary { background: var(--accent); border-color: var(--accent); color: var(--bg); }
</style>
