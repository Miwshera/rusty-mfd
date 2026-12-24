<script lang="ts">
  // The navigation at the bottom: the situation (follows the game), its second page, the data,
  // the settings and fullscreen. An amber dot on the first part: taps reach the game.
  import { actions } from '../../lib/actions.svelte';
  import { fullscreen } from '../../lib/fullscreen.svelte';
  import { nav, type ScreenId } from '../../lib/nav.svelte';
  import { pilotVariant } from '../../lib/layout.svelte';
  import { telemetry } from '../../lib/telemetry.svelte';
  import { t } from '../../lib/i18n/index.svelte';

  let { screen }: { screen: ScreenId } = $props();

  const ctx = $derived(telemetry.snap?.context);
  const waiting = $derived(telemetry.link === 'open' && (ctx?.kind === 'offline' || ctx?.kind === 'connecting'));
  const dot = $derived(waiting ? 'wait' : telemetry.link === 'open' && telemetry.snap?.status.state === 'connected' ? 'ok' : 'bad');
  const name = $derived(
    waiting ? t('context.standby') : !ctx ? '…' : t(ctx.kind === 'pilot' && pilotVariant(telemetry.snap) !== 'pilot' ? 'context.ground' : `context.${ctx.kind}`),
  );
  const tool = $derived(screen === 'settings' || screen === 'explorer');
  const hasMore = $derived(!tool && screen !== 'menu' && telemetry.link === 'open');
  const label = $derived(t(fullscreen.active ? 'rail.fullscreen.exit' : 'rail.fullscreen'));

  function home() {
    nav.more = false;
    nav.pin(null);
  }
</script>

<nav>
  <button class={{ active: !tool && !nav.more }} onclick={home} title={t('rail.auto.hint')}>
    <span class="name"><i class={dot}></i><span>{name}</span></span>
    {#if nav.pinned === null}<span class="auto">{t('rail.auto')}</span>{/if}
    {#if actions.on}<i class="taps" title={t('actions.on.hint')}></i>{/if}
  </button>
  <button class={{ active: hasMore && nav.more }} disabled={!hasMore} onclick={() => (nav.more = !nav.more)}>{t('rail.more')}</button>
  <button class={{ active: screen === 'explorer' }} onclick={() => nav.pin(screen === 'explorer' ? null : 'explorer')}>{t('rail.data')}</button>
  <button class={{ active: screen === 'settings' }} onclick={() => nav.pin(screen === 'settings' ? null : 'settings')}>{t('rail.setup')}</button>
  {#if fullscreen.available}
    <button data-fullscreen onclick={() => fullscreen.toggle()} title={label} aria-label={label}>
      <svg viewBox="0 0 24 24"><path d={fullscreen.active ? 'M9 4v5H4M15 4v5h5M9 20v-5H4M15 20v-5h5' : 'M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5'} /></svg>
    </button>
  {/if}
</nav>

<style>
  /* iPhones keep their lowest strip for the system's own gesture. */
  nav { flex: none; display: flex; background: var(--panel); border-top: 1px solid var(--line); padding-bottom: env(safe-area-inset-bottom, 0); }
  button {
    position: relative;
    flex: 1 1 0;
    min-width: 0;
    height: 56px;
    padding: 0 2px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
    font-family: var(--font-display);
    font-size: 15px;
    font-weight: 600;
    line-height: 1;
    letter-spacing: 0.02em;
    text-transform: uppercase;
    color: var(--muted);
    background: none;
    border: 0;
    border-top: 2px solid transparent;
    cursor: pointer;
    touch-action: manipulation;
  }
  button:first-child { flex-grow: 1.4; }
  .active { color: var(--accent-text); border-top-color: var(--accent); }
  button:disabled { color: var(--dim); cursor: default; }
  .name { display: flex; align-items: center; gap: 4px; max-width: 100%; }
  .name span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .auto { font-size: 14px; color: var(--accent); }
  i { flex: none; width: 6px; height: 6px; border-radius: 50%; background: var(--crit); }
  .ok { background: var(--ok); }
  .wait { background: var(--accent); }
  .taps { position: absolute; top: 5px; right: 8px; background: var(--accent); }
  svg { width: 22px; height: 22px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  /* On its side: a column at the left, the height is too precious for a line. */
  :global([data-wide='true']) nav { flex-direction: column; width: 80px; border-top: 0; border-right: 1px solid var(--line); padding: 0; }
  :global([data-wide='true']) button { flex: 1 1 0; width: 100%; height: auto; min-height: 52px; letter-spacing: 0; border-top: 0; border-left: 2px solid transparent; border-bottom: 1px solid var(--line); }
  :global([data-wide='true']) button:last-child { border-bottom: 0; }
  :global([data-wide='true']) .active { border-left-color: var(--accent); background: color-mix(in srgb, var(--accent) 12%, var(--panel)); }
  :global([data-wide='true']) button { padding: 0; }
  :global([data-wide='true']) .name { gap: 2px; }
</style>
