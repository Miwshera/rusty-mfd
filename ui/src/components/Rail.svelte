<script lang="ts">
  // Navigation: AUTO follows the game; the other buttons pin a screen until AUTO is pressed.
  // Horizontal (top or bottom) it spans the width, with icon and text in a row and a status
  // strip (health, money, frame rates); at the side it stacks, with a shorter status.
  import { nav, type ScreenId } from '../lib/nav.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { fieldLabel, t } from '../lib/i18n/index.svelte';
  import type { MessageKey } from '../lib/i18n/en';
  import type { RailPosition } from '../lib/rail.svelte';
  import { layout } from '../lib/layout.svelte';

  let {
    position,
    canArrange = false,
    onabout,
  }: { position: RailPosition; canArrange?: boolean; onabout?: () => void } = $props();
  const horizontal = $derived(position === 'top' || position === 'bottom');

  const ctx = $derived(telemetry.snap?.context);
  const game = $derived(telemetry.snap?.status.state);
  const dot = $derived(
    telemetry.link !== 'open' ? 'bad' : game === 'connected' ? 'ok' : game === 'connecting' ? 'wait' : 'bad',
  );

  const ITEMS: { id: ScreenId; label: MessageKey; icon: string }[] = [
    { id: 'explorer', label: 'rail.data', icon: 'M4 6h16M4 12h16M4 18h10' },
    { id: 'settings', label: 'rail.setup', icon: 'M12 8a4 4 0 1 0 0 8a4 4 0 1 0 0-8M12 2v3M12 19v3M2 12h3M19 12h3M5 5l2 2M17 17l2 2M5 19l2-2M17 7l2-2' },
  ];

  // Shown while the game sends them, in this order of importance. A horizontal bar drops from
  // the end what does not fit; the side has room for two short ones.
  const WIDE = ['health', 'uec', 'fps', 'server_fps', 'ping'];
  const SIDE = ['health', 'fps'];
  const status = $derived(
    (horizontal ? WIDE : SIDE)
      .map((id) => ({ id, r: telemetry.field(id) }))
      .filter((s) => s.r !== undefined),
  );
</script>

<nav class={['rail', position, { horizontal }]}>
  <button class={['auto', { active: nav.pinned === null }]} onclick={() => nav.pin(null)} title={t('rail.auto.hint')}>
    <span class="dot {dot}"></span>
    <span class="lbl">{ctx ? t(`context.${ctx.kind}`) : '…'}</span>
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
  {#if onabout}
    <button class="about" onclick={onabout} title={t('about.open')} aria-label={t('about.open')}>
      <svg viewBox="0 0 24 24"><path d="M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M12 11v6M12 7.5v.5" /></svg>
    </button>
  {/if}

  {#if status.length}
    <div class="status">
      {#each status as s (s.id)}
        <div class={['stat', s.r?.level]} title={telemetry.def(s.id)?.long_label}>
          <span class="k">{fieldLabel(telemetry.def(s.id), s.id)}</span>
          <span class="v">{s.r?.text}</span>
        </div>
      {/each}
    </div>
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
  /* About: an icon only, a small square beside the screens. */
  .about { flex: none; color: var(--muted); }
  .horizontal .about { width: calc(var(--rail-h) - 2 * var(--u)); padding: 0; justify-content: center; }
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
  .wait { background: var(--warn); animation: blink 1s steps(2) infinite; }
  .bad { background: var(--crit); }

  .status {
    margin-top: auto;
    display: flex;
    flex-direction: column;
    gap: calc(var(--u) * 0.5);
    font-variant-numeric: tabular-nums;
    min-width: 0;
  }
  /* Items that do not fit wrap into a second line, which is cut off: they simply drop out. */
  .horizontal .status {
    flex: 1;
    margin: 0;
    flex-direction: row;
    flex-wrap: wrap;
    justify-content: flex-end;
    column-gap: calc(var(--u) * 3);
    padding-right: var(--u);
    height: 100%;
    overflow: hidden;
  }
  .horizontal .stat { flex: none; height: 100%; align-items: center; }
  .stat { display: flex; flex-direction: column; align-items: center; min-width: 0; }
  .horizontal .stat { flex-direction: row; gap: calc(var(--u) * 0.8); }
  .k { white-space: nowrap; font-family: var(--font-display); font-size: var(--fs-s); font-weight: 600; letter-spacing: 0.08em; color: var(--muted); }
  .v { font-family: var(--font-display); font-size: var(--fs-l); font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 100%; }

  .stat.warning .v, .stat.danger .v { color: var(--warn); }
  .stat.critical .v { color: var(--crit); }
</style>
