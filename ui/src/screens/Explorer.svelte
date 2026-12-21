<script lang="ts">
  // Shows every field the API offers, live, grouped by sub-frame, plus the extra data.
  // This is the tool for deciding what the real screens show.
  import { telemetry } from '../lib/telemetry.svelte';
  import { fieldLongLabel, t, value } from '../lib/i18n/index.svelte';
  import type { FieldDef } from '../lib/types';

  type Tab = FieldDef['group'] | 'data';
  const TABS: Tab[] = ['vehicle', 'actor', 'weapons', 'turret', 'game', 'force_feedback', 'data'];

  let tab = $state<Tab>('vehicle');
  let onlyPresent = $state(false);

  const snap = $derived(telemetry.snap);
  const defs = $derived((telemetry.hello?.catalog ?? []).filter((d) => d.group === tab));
  const shown = $derived(onlyPresent ? defs.filter((d) => snap?.fields[d.id]) : defs);
  const counts = $derived.by(() => {
    const c: Record<string, [number, number]> = {};
    for (const d of telemetry.hello?.catalog ?? []) {
      const e = (c[d.group] ??= [0, 0]);
      e[1]++;
      if (snap?.fields[d.id]) e[0]++;
    }
    return c;
  });
  const dataJson = $derived(
    snap ? JSON.stringify({ context: snap.context, sub: snap.sub, seq: snap.seq, data: snap.data }, null, 2) : '',
  );
</script>

<div class="explorer">
  <header>
    <div class="ctx">
      <span class="k">{t('explorer.context')}</span>
      <b>{snap ? t(`context.${snap.context.kind}`) : '—'}</b>
      {#if snap?.context.kind === 'pilot'}<span class="tag">{snap.context.vehicle}</span>{/if}
      {#if snap?.sub.quantum}<span class="tag hot">QT {snap.sub.quantum}</span>{/if}
      {#if snap?.sub.operator_mode}<span class="tag">{snap.sub.operator_mode}</span>{/if}
      {#if snap?.sub.menu_open}<span class="tag">{t('explorer.menu_open')}</span>{/if}
    </div>
    <div class="present">
      {#each Object.entries(snap?.data.present ?? {}) as [name, on] (name)}
        <span class={["pf", { on }]}>{name}</span>
      {/each}
      <span class="seq muted">#{snap?.seq ?? 0}</span>
    </div>
  </header>

  <nav>
    {#each TABS as id (id)}
      <button class={{ active: tab === id }} onclick={() => (tab = id)}>
        {t(`explorer.tab.${id}`)}
        {#if id !== 'data'}<small>{counts[id]?.[0] ?? 0}/{counts[id]?.[1] ?? 0}</small>{/if}
      </button>
    {/each}
    <label class="toggle"><input type="checkbox" bind:checked={onlyPresent} /> {t('explorer.with_data')}</label>
  </nav>

  <div class="content">
    {#if tab === 'data'}
      <pre>{dataJson}</pre>
    {:else}
      <div class="grid">
        {#each shown as d (d.id)}
          {const r = $derived(snap?.fields[d.id])}
          <div class={["cell", r?.level, { empty: !r }]} title={d.source}>
            <div class="top"><span class="label">{fieldLongLabel(d, d.id)}</span><span class="kind">{d.kind}</span></div>
            <div class="val">{value(r?.text) ?? '—'}</div>
            <div class="id">{d.id}{#if r?.state}<span class="state"> · {r.state}</span>{/if}{#if d.toggle_action}<span class="act"> · ⚡{d.toggle_action}</span>{/if}</div>
          </div>
        {/each}
      </div>
    {/if}
  </div>
</div>

<style>
  .explorer { height: 100%; display: flex; flex-direction: column; gap: var(--u); min-height: 0; }
  header { display: flex; justify-content: space-between; align-items: center; gap: calc(var(--u) * 2); flex-wrap: wrap; }
  .ctx { display: flex; align-items: baseline; gap: var(--u); font-size: var(--fs-m); }
  .k { color: var(--muted); font-size: var(--fs-xs); letter-spacing: 0.1em; text-transform: uppercase; }
  .tag { font-size: var(--fs-xs); padding: 0.1em 0.5em; border: 1px solid var(--line); border-radius: 999px; color: var(--muted); text-transform: uppercase; }
  .hot { color: var(--accent); border-color: var(--accent); }
  .present { display: flex; gap: calc(var(--u) * 0.6); align-items: center; flex-wrap: wrap; }
  .pf { font-size: var(--fs-xs); padding: 0.1em 0.5em; border-radius: calc(var(--radius) * 0.5); background: var(--track); color: var(--dim); }
  .pf.on { color: var(--bg); background: var(--ok); }
  .seq { font-size: var(--fs-xs); font-variant-numeric: tabular-nums; }
  nav { display: flex; gap: calc(var(--u) * 0.6); align-items: center; flex-wrap: wrap; }
  nav button {
    min-height: calc(var(--hit) * 0.8);
    padding: 0 calc(var(--u) * 1.8);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    color: var(--muted);
    cursor: pointer;
  }
  nav button small { margin-left: 0.4em; color: var(--dim); }
  nav button.active { color: var(--bg); background: var(--accent); border-color: var(--accent); }
  nav button.active small { color: color-mix(in srgb, var(--bg) 70%, transparent); }
  .toggle { margin-left: auto; font-size: var(--fs-s); color: var(--muted); display: flex; gap: 0.4em; align-items: center; }
  .toggle input { width: 1.2em; height: 1.2em; accent-color: var(--accent); }
  .content { flex: 1; min-height: 0; overflow-y: auto; overscroll-behavior: contain; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(calc(var(--fs) * 13), 1fr)); gap: calc(var(--u) * 0.8); }
  .cell { background: var(--panel); border: 1px solid var(--line); border-radius: calc(var(--radius) * 0.7); padding: calc(var(--u) * 1) calc(var(--u) * 1.4); min-width: 0; }
  .top { display: flex; justify-content: space-between; gap: var(--u); }
  .label { font-size: var(--fs-xs); color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .kind { font-size: var(--fs-xs); color: var(--dim); }
  .val { font-size: var(--fs-l); font-variant-numeric: tabular-nums; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .id { font-size: var(--fs-xs); color: var(--dim); font-family: ui-monospace, 'Cascadia Mono', monospace; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .state { color: var(--muted); }
  .act { color: var(--accent); opacity: 0.7; }
  .empty .val { color: var(--dim); }
  .empty { opacity: 0.6; }
  .warning .val { color: var(--warn); }
  .danger .val, .critical .val { color: var(--danger); }
  pre { margin: 0; font-size: var(--fs-s); color: var(--muted); font-family: ui-monospace, 'Cascadia Mono', monospace; user-select: text; -webkit-user-select: text; }
</style>
