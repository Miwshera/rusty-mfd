<script lang="ts">
  // Navigation: AUTO follows the game; the other buttons pin a screen until AUTO is pressed.
  // Horizontal (top or bottom) it spans the width, with icon and text in a row; at the side it
  // stacks. Debug statistics have their own strip (DebugStrip).
  import { nav, type ScreenId } from '../lib/nav.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { t } from '../lib/i18n/index.svelte';
  import type { MessageKey } from '../lib/i18n/en';
  import type { RailPosition } from '../lib/rail.svelte';
  import { layout } from '../lib/layout.svelte';
  import { fullscreen } from '../lib/fullscreen.svelte';
  import { actions } from '../lib/actions.svelte';

  let {
    position,
    canArrange = false,
    onabout,
  }: { position: RailPosition; canArrange?: boolean; onabout?: () => void } = $props();
  const horizontal = $derived(position === 'top' || position === 'bottom');

  const ctx = $derived(telemetry.snap?.context);
  const game = $derived(telemetry.snap?.status.state);
  // While the game is closed, "offline" and "connecting" alternate: both are standby.
  const waiting = $derived(telemetry.link === 'open' && (ctx?.kind === 'offline' || ctx?.kind === 'connecting'));
  const dot = $derived(waiting ? 'wait' : telemetry.link === 'open' && game === 'connected' ? 'ok' : 'bad');

  const ITEMS: { id: ScreenId; label: MessageKey; icon: string }[] = [
    { id: 'explorer', label: 'rail.data', icon: 'M4 6h16M4 12h16M4 18h10' },
    { id: 'settings', label: 'rail.setup', icon: 'M12 8a4 4 0 1 0 0 8a4 4 0 1 0 0-8M12 2v3M12 19v3M2 12h3M19 12h3M5 5l2 2M17 17l2 2M5 19l2-2M17 7l2-2' },
  ];

</script>

<nav class={['rail', position, { horizontal }]}>
  <button class={['auto', { active: nav.pinned === null }]} onclick={() => nav.pin(null)} title={t('rail.auto.hint')}>
    <span class="dot {dot}"></span>
    <span class="lbl">{waiting ? t('context.standby') : ctx ? t(ctx.kind === 'pilot' && (ctx.vehicle === 'ground' || ctx.vehicle === 'gravlev') ? 'context.ground' : `context.${ctx.kind}`) : '…'}</span>
    <span class="sub">{t('rail.auto')}</span>
  </button>
  {#each ITEMS as item (item.id)}
    <button class={{ active: nav.pinned === item.id }} onclick={() => nav.pin(nav.pinned === item.id ? null : item.id)}>
      <svg viewBox="0 0 24 24"><path d={item.icon} /></svg>
      <span class="sub">{t(item.label)}</span>
    </button>
  {/each}
  {#if canArrange}
    <!-- Arrange the panels of this screen. -->
    <button class={['arrange', { active: layout.editing }]} onclick={() => (layout.editing ? layout.done() : (layout.editing = true))} title={t('layout.edit.hint')}>
      <svg viewBox="0 0 24 24"><path d="M4 20h4L19 9l-4-4L4 16v4M14 6l4 4" /></svg>
      <span class="sub">{t('layout.edit')}</span>
    </button>
  {/if}
  {#if actions.on}
    <!-- Taps on this display reach the game. -->
    <span class="actions-on" title={t('actions.on.hint')}><span class="pip"></span>{t('actions.on')}</span>
  {/if}
  {#if fullscreen.available}
    {const label = $derived(t(fullscreen.active ? 'rail.fullscreen.exit' : 'rail.fullscreen'))}
    <button class="about" data-fullscreen onclick={() => fullscreen.toggle()} title={label} aria-label={label}>
      <svg viewBox="0 0 24 24"><path d={fullscreen.active ? 'M9 4v5H4M15 4v5h5M9 20v-5H4M15 20v-5h5' : 'M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5'} /></svg>
    </button>
  {/if}
  {#if onabout}
    <button class="about" onclick={onabout} title={t('about.open')} aria-label={t('about.open')}>
      <svg viewBox="0 0 24 24"><path d="M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M12 11v6M12 7.5v.5" /></svg>
    </button>
  {/if}

</nav>

<style>
  .rail {
    flex: none;
    display: flex;
    flex-direction: column;
    gap: var(--u);
    /* A fixed width: the status text ("Offline", "Connecting" …) must not move the layout. */
    width: var(--rail-w);
    max-width: var(--rail-w);
    overflow: hidden;
    padding: var(--u);
    background: var(--panel);
    min-width: 0;
    min-height: 0;
  }
  .left { border-right: 1px solid var(--line); }
  .right { border-left: 1px solid var(--line); }
  .top { border-bottom: 1px solid var(--line); }
  .bottom { border-top: 1px solid var(--line); }

  .horizontal {
    flex-direction: row;
    align-items: stretch;
    width: auto;
    max-width: none;
    height: var(--rail-h);
  }

  button {
    flex: 1;
    max-height: calc(var(--hit) * 1.8);
    min-height: var(--hit);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: calc(var(--u) * 0.4);
    background: transparent;
    border: 1px solid transparent;
    border-radius: var(--radius);
    color: var(--muted);
    cursor: pointer;
    padding: calc(var(--u) * 0.5) calc(var(--u) * 0.5);
    min-width: 0;
  }
  .horizontal button {
    flex: none;
    flex-direction: row;
    gap: var(--u);
    max-height: none;
    min-height: 0;
    padding: 0 calc(var(--u) * 2);
  }
  /* Fixed, wide enough for the longest status in any language; a longer one is cut. */
  .horizontal .auto { width: calc(var(--fs) * 13); justify-content: flex-start; }
  .horizontal .auto .lbl { flex: 1; min-width: 0; text-align: left; }
  /* Fullscreen and About: an icon only, a small square beside the screens. */
  .about { flex: none; color: var(--muted); }
  .horizontal .about { width: calc(var(--rail-h) - 2 * var(--u)); padding: 0; justify-content: center; }
  /* Game actions are on: a small amber tag, at the far end of a horizontal rail. */
  .actions-on {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.4em;
    padding: calc(var(--u) * 0.4) calc(var(--u) * 0.8);
    font-family: var(--font-display);
    font-size: var(--fs-xs);
    font-weight: 600;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    text-align: center;
    color: var(--accent-text);
    border: 1px solid color-mix(in srgb, var(--accent) 60%, var(--line));
    border-radius: calc(var(--radius) * 0.6);
  }
  .horizontal .actions-on { margin-left: auto; align-self: center; flex: 0 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; font-size: var(--fs-s); white-space: nowrap; }
  /* Phones held upright: icons without text, so that every button fits. */
  .horizontal { container-type: inline-size; }
  @container (max-width: 520px) {
    .horizontal button:not(.auto) { flex: 1 1 0; padding: 0; }
    .horizontal button:not(.auto) .sub { display: none; }
    .horizontal .auto { flex: none; width: calc(var(--fs) * 9); padding: 0 var(--u); }
    .horizontal .actions-on { flex: none; margin-left: 0; font-size: 0; gap: 0; padding: var(--u); }
    .horizontal .pip { width: 9px; height: 9px; }
  }
  .pip { width: 0.5em; height: 0.5em; border-radius: 50%; background: var(--accent); flex: none; }
  button.active { border-color: var(--line); background: var(--track); color: var(--text); }
  .auto.active { border-color: color-mix(in srgb, var(--accent) 60%, var(--line)); }
  .lbl { font-family: var(--font-display); font-size: var(--fs-s); font-weight: 600; letter-spacing: 0.04em; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 100%; }
  .horizontal .lbl { font-size: var(--fs-m); }
  .sub { font-family: var(--font-display); font-size: var(--fs-xs); font-weight: 600; letter-spacing: 0.12em; text-transform: uppercase; }
  .horizontal .sub { font-size: var(--fs-s); }
  .auto.active .sub { color: var(--accent); }
  svg { flex: none; width: calc(var(--fs) * 1.5); height: calc(var(--fs) * 1.5); fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; }
  .horizontal svg { width: calc(var(--fs) * 1.2); height: calc(var(--fs) * 1.2); }
  .dot { flex: none; width: 0.7em; height: 0.7em; border-radius: 50%; }
  .ok { background: var(--ok); box-shadow: 0 0 6px var(--ok); }
  .wait { background: var(--accent); }
  .bad { background: var(--crit); }
  /* Tablets: equal parts from edge to edge, the part in use marked at the edge. */
  :global([data-tablet='true']) .rail { gap: 0; padding: 0; }
  :global([data-tablet='true']) button { position: relative; flex: 1 1 0; width: auto; max-height: none; min-height: var(--hit); padding: 2px; border: 0; border-radius: 0; gap: calc(var(--px) * 3); flex-direction: column; justify-content: center; box-shadow: 0 1px 0 var(--line), 1px 0 0 var(--line); }
  :global([data-tablet='true']) .horizontal .auto { width: auto; justify-content: center; }
  :global([data-tablet='true']) .horizontal .auto .lbl { flex: none; font-size: var(--fs-m); text-align: center; }
  :global([data-tablet='true']) button.active { color: var(--accent-text); background: color-mix(in srgb, var(--accent) 13%, var(--panel)); }
  :global([data-tablet='true']) button.active::before { content: ''; position: absolute; inset: 0 auto 0 0; width: 2px; background: var(--accent); }
  :global([data-tablet='true']) .horizontal button.active::before { inset: 0 0 auto 0; width: auto; height: 2px; }
  :global([data-tablet='true']) .lbl { font-size: var(--fs-m); text-transform: uppercase; letter-spacing: 0; }
  :global([data-tablet='true']) .sub { letter-spacing: 0.02em; }
  :global([data-tablet='true']) .dot { width: 8px; height: 8px; box-shadow: none; }
  :global([data-tablet='true']) .horizontal .dot { position: absolute; top: 8px; left: 10px; }
  :global([data-tablet='true']) .actions-on { position: absolute; z-index: 1; margin: 0; padding: 0; border: 0; font-size: 0; }
  :global([data-tablet='true']) .left .actions-on { top: 7px; left: calc(var(--rail-w) - 15px); }
  :global([data-tablet='true']) .horizontal .actions-on { font-size: 0; }
  :global([data-tablet='true']) .actions-on .pip { width: 7px; height: 7px; }
  :global([data-tablet='true']) .horizontal .actions-on { top: 9px; left: 24px; }
  :global([data-tablet='true']) .rail { position: relative; }
</style>
