<script lang="ts">
  // Shows every field the API offers, live, by sub-frame and section, plus the structured data
  // (DataView). The reference for curious players and for deciding what the real screens show.
  import { telemetry } from '../lib/telemetry.svelte';
  import { fieldLongLabel, t, value } from '../lib/i18n/index.svelte';
  import { display } from '../lib/profile.svelte';
  import { SECTIONS, sectionOf, type Group, type Section } from '../lib/sections';
  import Head from './phone/Head.svelte';
  import DataView from '../components/DataView.svelte';
  import type { FieldDef, Reading } from '../lib/types';

  type Tab = Exclude<Group, 'other'> | 'data';
  const TABS: Tab[] = ['vehicle', 'actor', 'weapons', 'turret', 'game', 'force_feedback', 'data'];

  let tab = $state<Tab>('vehicle');
  let onlyPresent = $state(false);
  let query = $state('');

  // On bar displays the categories become a list at the side, as in the settings.
  const bar = $derived(display.layout === 'bar');
  const snap = $derived(telemetry.snap);
  const catalog = $derived(telemetry.hello?.catalog ?? []);

  const counts = $derived.by(() => {
    const c: Record<string, [number, number]> = {};
    for (const d of catalog) {
      const e = (c[d.group] ??= [0, 0]);
      e[1]++;
      if (snap?.fields[d.id]) e[0]++;
    }
    return c;
  });

  // With a filter, matches from every category; else the fields of the chosen one.
  const needle = $derived(query.trim().toLowerCase());
  const matches = (d: FieldDef) =>
    !needle ||
    d.id.includes(needle) ||
    fieldLongLabel(d, d.id).toLowerCase().includes(needle) ||
    d.label.toLowerCase().includes(needle);
  const sections = $derived.by(() => {
    const defs = catalog.filter(
      (d) => (needle ? true : d.group === tab) && matches(d) && (!onlyPresent || snap?.fields[d.id]),
    );
    const order = needle
      ? (Object.values(SECTIONS).flat() as Section[])
      : ([...(SECTIONS[tab as Group] ?? [])] as Section[]);
    return order
      .map((id) => ({ id, defs: defs.filter((d) => sectionOf(d) === id) }))
      .filter((s) => s.defs.length);
  });

  /** "5,094 m" → value "5,094", unit "m"; texts without a trailing unit stay whole. */
  function split(r: Reading | undefined): [string, string] {
    const text = value(r?.text) ?? '—';
    const m = /^(.*\d.*?)\s+([^\d\s]+)$/.exec(text);
    return m ? [m[1], m[2]] : [text, ''];
  }

  const PRESENT = ['vehicle', 'actor', 'weapons', 'turret', 'force_feedback', 'debug'] as const;
</script>

{#snippet categories()}
  {#each TABS as id (id)}
    <button class={['cat', { active: tab === id && !needle }]} onclick={() => ((tab = id), (query = ''))}>
      <span>{t(`explorer.tab.${id}`)}</span>
      {#if id !== 'data'}<small>{counts[id]?.[0] ?? 0}/{counts[id]?.[1] ?? 0}</small>{/if}
    </button>
  {/each}
{/snippet}

{#snippet tools()}
  <input class="filter" type="search" bind:value={query} placeholder={t('explorer.filter')} spellcheck="false" />
  <label class="toggle"><input type="checkbox" bind:checked={onlyPresent} /> {t('explorer.with_data')}</label>
{/snippet}

{#if display.hand}
  <div class="pdata">
    <Head title={t('rail.data')}><span class="k">{snap ? t(`context.${snap.context.kind}`) : '—'}</span></Head>
    <input class="filter" type="search" bind:value={query} placeholder={t('explorer.filter')} spellcheck="false" />
    <div class="chips">{@render categories()}</div>
    <div class="plist">
      {#if tab === 'data' && !needle}<DataView />
      {:else}
        {#each sections as s (s.id)}
          <h3><span>{t(`section.${s.id}`)}</span></h3>
          <div class="rows">
            {#each s.defs as d (d.id)}
              {const [v, unit] = $derived(split(snap?.fields[d.id]))}
              <div class={['prow', snap?.fields[d.id]?.level, { empty: !snap?.fields[d.id] }]}>
                <div class="names"><span>{fieldLongLabel(d, d.id)}</span><span class="pid">{d.id}</span></div>
                <div class="pval">{v}{#if unit}<small>{unit}</small>{/if}</div>
              </div>
            {/each}
          </div>
        {:else}<p class="empty-note">{t('explorer.no_results')}</p>{/each}
      {/if}
    </div>
  </div>
{:else}
<div class={['explorer', { bar }]}>
  {#if bar}
    <nav class="side">
      {@render categories()}
      <div class="side-tools">{@render tools()}</div>
    </nav>
  {/if}

  <div class="main">
    <header>
      <div class="ctx">
        <span class="k">{t('explorer.context')}:</span>
        <b>{snap ? t(`context.${snap.context.kind}`) : '—'}</b>
        {#if snap?.context.kind === 'pilot'}<span class="tag">{snap.context.vehicle}</span>{/if}
        {#if snap?.sub.operator_mode}<span class="tag info">{value(snap.sub.operator_mode)}</span>{/if}
        {#if snap?.sub.quantum}<span class="tag hot">QT {snap.sub.quantum}</span>{/if}
        {#if snap?.sub.menu_open}<span class="tag">{t('explorer.menu_open')}</span>{/if}
      </div>
      <div class="present">
        <span class="k">{t('explorer.frames')}:</span>
        {#each PRESENT as name (name)}
          <span class={['pf', { on: snap?.data.present[name] }]}>{name}</span>
        {/each}
        <span class="seq">#{(snap?.seq ?? 0).toLocaleString()}</span>
      </div>
    </header>

    {#if !bar}
      <nav class="tabs">
        {@render categories()}
        <div class="tools">{@render tools()}</div>
      </nav>
    {/if}

    <div class="content">
      {#if tab === 'data' && !needle}
        <DataView />
      {:else if !sections.length}
        <p class="empty-note">{t('explorer.no_results')}</p>
      {:else}
        {#each sections as s (s.id)}
          <section>
            <h3><span>{t(`section.${s.id}`)}</span><small>{t('explorer.fields', { n: s.defs.length })}</small></h3>
            <div class="grid">
              {#each s.defs as d (d.id)}
                {const r = $derived(snap?.fields[d.id])}
                {const [v, unit] = $derived(split(r))}
                <div class={['cell', r?.level, { empty: !r, on: r?.on === true, off: r?.on === false }]}>
                  <div class="top"><span class="label" title={fieldLongLabel(d, d.id)}>{fieldLongLabel(d, d.id)}</span><span class="kind">{d.kind}</span></div>
                  <div class="val">{v}{#if unit}<small>{unit}</small>{/if}</div>
                  <div class="foot">
                    <span class="id" title={d.source}>{d.id}{#if r?.state}<span class="state"> · {value(r.state)}</span>{/if}</span>
                    {#if d.toggle_action}
                      <svg class="act" viewBox="0 0 24 24" aria-label={d.toggle_action}><title>{d.toggle_action}</title><path d="M13 2L4 14h7l-1 8 9-12h-7z" /></svg>
                    {/if}
                  </div>
                </div>
              {/each}
            </div>
          </section>
        {/each}
      {/if}
    </div>
  </div>
</div>
{/if}

<style>
  .explorer { height: 100%; min-height: 0; display: flex; gap: var(--gap); }
  .main { flex: 1; min-width: 0; min-height: 0; display: flex; flex-direction: column; gap: calc(var(--u) * 1.2); }

  /* Context line */
  header { display: flex; justify-content: space-between; align-items: center; gap: calc(var(--u) * 2); flex-wrap: wrap; }
  .ctx, .present { display: flex; align-items: center; gap: calc(var(--u) * 0.7); flex-wrap: wrap; }
  .k { font-family: var(--font-display); font-size: var(--fs-s); font-weight: 600; letter-spacing: 0.1em; text-transform: uppercase; color: var(--muted); }
  .ctx b { font-family: var(--font-display); font-size: var(--fs-m); font-weight: 700; letter-spacing: 0.06em; text-transform: uppercase; margin-right: calc(var(--u) * 0.5); }
  .tag, .pf {
    font-family: var(--font-display);
    font-size: var(--fs-xs);
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    padding: 0.2em 0.6em;
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.4);
    color: var(--muted);
    background: var(--raised);
  }
  .tag.info { color: var(--info); border-color: color-mix(in srgb, var(--info) 45%, var(--line)); }
  .tag.hot { color: var(--accent-text); border-color: color-mix(in srgb, var(--accent) 60%, var(--line)); }
  .pf { text-transform: none; font-family: ui-monospace, 'Cascadia Mono', monospace; font-weight: 500; color: var(--dim); background: none; }
  .pf.on { color: var(--ok); border-color: color-mix(in srgb, var(--ok) 45%, var(--line)); background: color-mix(in srgb, var(--ok) 10%, transparent); }
  .seq { font-family: ui-monospace, 'Cascadia Mono', monospace; font-size: var(--fs-xs); color: var(--dim); font-variant-numeric: tabular-nums; margin-left: calc(var(--u) * 0.5); }

  /* Categories: tabs on top, or a list at the side on bar displays */
  .tabs { display: flex; align-items: center; gap: calc(var(--u) * 0.6); flex-wrap: wrap; padding-bottom: calc(var(--u) * 1.2); border-bottom: 1px solid var(--line); }
  .cat {
    display: inline-flex;
    align-items: center;
    gap: calc(var(--u) * 0.8);
    min-height: var(--hit);
    padding: 0 calc(var(--u) * 1.6);
    font-family: var(--font-display);
    font-size: var(--fs-m);
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--muted);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.5);
    cursor: pointer;
  }
  .cat small { font-family: ui-monospace, 'Cascadia Mono', monospace; font-size: var(--fs-xs); font-weight: 500; letter-spacing: 0; color: var(--dim); }
  .cat.active { color: var(--text); border-color: var(--accent); background: var(--raised); }
  .cat.active small { color: var(--accent-text); }
  .tools { margin-left: auto; display: flex; align-items: center; gap: calc(var(--u) * 1.6); }
  .side {
    flex: 0 0 calc(var(--fs) * 15);
    display: flex;
    flex-direction: column;
    gap: calc(var(--u) * 0.5);
    padding: var(--u);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    min-height: 0;
    overflow-y: auto;
  }
  .side .cat { justify-content: space-between; min-height: calc(var(--hit) * 0.85); background: none; border-color: transparent; }
  .side .cat.active { border-color: var(--accent); background: var(--raised); }
  /* High bars have the room for full touch targets. */
  :global([data-tall='true']) :is(.side .cat, .side .filter, .side .toggle) { min-height: var(--hit); }
  .side-tools { margin-top: auto; display: flex; flex-direction: column; gap: var(--u); padding-top: var(--u); border-top: 1px solid var(--line); }
  .filter {
    min-height: calc(var(--hit) * 0.85);
    width: calc(var(--fs) * 16);
    max-width: 100%;
    padding: 0 calc(var(--u) * 1.4);
    background: var(--track);
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.5);
    font-family: var(--font-body);
    font-size: var(--fs-m);
    color: var(--text);
    user-select: text;
    -webkit-user-select: text;
  }
  .side .filter { width: 100%; }
  .filter:focus { outline: 1px solid var(--accent); }
  .toggle { display: flex; gap: calc(var(--u) * 0.8); align-items: center; font-family: var(--font-display); font-size: var(--fs-s); font-weight: 700; letter-spacing: 0.06em; text-transform: uppercase; color: var(--muted); white-space: nowrap; cursor: pointer; }
  .toggle input { width: 1.25em; height: 1.25em; accent-color: var(--accent); }

  /* Fields */
  .content { flex: 1; min-height: 0; overflow-y: auto; overscroll-behavior: contain; display: flex; flex-direction: column; gap: calc(var(--gap) * 1.4); }
  h3 {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    margin: 0 0 var(--u);
    padding-bottom: calc(var(--u) * 0.8);
    border-bottom: 1px solid var(--line);
    font-family: var(--font-display);
    font-size: var(--fs-m);
    font-weight: 600;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--muted);
  }
  h3 small { font-family: ui-monospace, 'Cascadia Mono', monospace; font-size: var(--fs-xs); font-weight: 400; letter-spacing: 0; color: var(--dim); text-transform: none; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(calc(var(--fs) * 14), 1fr)); gap: calc(var(--u) * 0.9); }
  .cell {
    display: flex;
    flex-direction: column;
    gap: calc(var(--u) * 0.3);
    min-width: 0;
    padding: calc(var(--u) * 1.1) calc(var(--u) * 1.4) calc(var(--u) * 0.9);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.6);
  }
  .top { display: flex; justify-content: space-between; align-items: baseline; gap: var(--u); }
  .label { font-size: var(--fs-s); font-weight: 500; color: var(--text); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .kind { flex: none; font-family: ui-monospace, 'Cascadia Mono', monospace; font-size: var(--fs-xs); color: var(--dim); }
  .val {
    font-family: var(--font-display);
    font-size: var(--fs-xl);
    font-weight: 600;
    line-height: 1.15;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .val small { margin-left: 0.25em; font-size: 0.55em; font-weight: 600; color: var(--muted); }
  .foot { display: flex; justify-content: space-between; align-items: center; gap: var(--u); padding-top: calc(var(--u) * 0.6); border-top: 1px solid color-mix(in srgb, var(--line) 70%, transparent); }
  .id { font-family: ui-monospace, 'Cascadia Mono', monospace; font-size: var(--fs-xs); color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; min-width: 0; }
  .state { color: var(--text); }
  .act { flex: none; width: 1.1em; height: 1.1em; fill: var(--accent); opacity: 0.85; }
  .on .val { color: var(--ok); }
  .off .val { color: var(--muted); }
  .warning .val { color: var(--warn); }
  .danger .val, .critical .val { color: var(--crit); }
  .empty { opacity: 0.55; }
  .empty .val { color: var(--dim); }
  .empty-note { margin: 0; color: var(--muted); font-size: var(--fs-m); }

  /* Bar displays: less height for the context line, more for the fields */
  .bar .main { gap: var(--u); }
  .bar .grid { grid-template-columns: repeat(auto-fill, minmax(calc(var(--fs) * 13), 1fr)); }
  /* Phones: one field per row. */
  .pdata { height: 100%; display: flex; flex-direction: column; gap: 8px; }
  .pdata .filter { flex: none; width: 100%; min-height: 52px; font-size: 16px; }
  .chips { flex: none; display: flex; gap: 8px; overflow-x: auto; scrollbar-width: none; }
  .chips .cat { flex: none; font-size: 15px; font-weight: 600; border-radius: 8px; }
  .chips .cat small { font-family: var(--font-display); font-size: 14px; font-weight: 600; color: var(--muted); }
  .chips .cat.active { color: var(--accent-text); }
  .plist { flex: 1; min-height: 0; overflow-y: auto; overscroll-behavior: contain; }
  .plist h3 { margin: 10px 0 6px; }
  .plist h3:first-child { margin-top: 0; }
  .rows { background: var(--panel); border: 1px solid var(--line); border-radius: 10px; }
  .prow { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 8px 12px; border-top: 1px solid var(--line); }
  .prow:first-child { border-top: 0; }
  .names { display: flex; flex-direction: column; min-width: 0; font-size: 15px; font-weight: 500; overflow-wrap: anywhere; }
  .pid { font-size: 14px; font-weight: 400; color: var(--muted); }
  .pval { flex: 0 1 auto; text-align: right; font-size: 17px; font-weight: 600; font-variant-numeric: tabular-nums; overflow-wrap: anywhere; }
  .pval small { margin-left: 4px; font-size: 14px; color: var(--muted); }
  .prow.empty .pval { color: var(--dim); }
  .prow.warning .pval { color: var(--warn); }
  .prow.danger .pval, .prow.critical .pval { color: var(--danger); }
  /* On its side: search and categories at the left, the rows at the right. */
  :global([data-beside='true']) .pdata { display: grid; grid-template-columns: minmax(0, 0.6fr) minmax(0, 1fr); grid-template-rows: auto auto minmax(0, 1fr); }
  :global([data-beside='true']) .pdata .plist { grid-column: 2; grid-row: 1 / -1; }
  :global([data-beside='true']) .chips { flex-direction: column; min-height: 0; overflow: hidden auto; }
  :global([data-beside='true']) .chips .cat { width: 100%; justify-content: space-between; }
</style>
