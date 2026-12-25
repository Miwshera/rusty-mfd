<script lang="ts">
  import { telemetry } from '../lib/telemetry.svelte';
  import { t, value } from '../lib/i18n/index.svelte';
  import { display } from '../lib/profile.svelte';

  // `head`: false when the panel shows the preset and the ready count in its head (WeaponsHead).
  // `boxed`: each group as a raised row; `columns`: groups side by side (wide panels).
  let {
    max = 8,
    head = true,
    boxed = false,
    columns = 1,
    countermeasures = true,
  }: {
    max?: number;
    head?: boolean;
    boxed?: boolean;
    columns?: number;
    /** False outside the pilot seat: the game always says 0 there. */
    countermeasures?: boolean;
  } = $props();
  const w = $derived(telemetry.snap?.data.weapons);
  // Groups that did not fit: the high bars say how many there are.
  const hidden = $derived((display.tall || display.tablet) && w ? Math.max(0, w.groups.length - max) : 0);
  // Ground vehicles carry none: a 0 there is no warning.
  const ship = $derived(telemetry.snap?.context.kind === 'pilot' && telemetry.snap.context.vehicle === 'ship');
  const allReady = $derived(!!w && w.groups.length > 0 && w.groups.every((g) => g.ready === g.count));
</script>

{#if w}
  <div class={['weapons', { boxed }]}>
    {#if head}<div class="preset"><span>{w.preset_name || t('weapons.preset', { n: w.preset_index + 1 })}</span>
      <span class={['count', { all: allReady }]}>{t('weapons.ready', { ready: telemetry.text('wpn_ready_count'), total: telemetry.text('wpn_total_count') })}</span></div>{/if}
    <ul style:--cols={columns}>
      {#each w.groups.slice(0, max) as g, i (i)}
        <li
          class={{
            ready: g.ready === g.count,
            partial: g.ready > 0 && g.ready < g.count,
            off: g.powered === 0,
            out: g.in_preset === 0,
          }}
        >
          <span class="dot"></span>
          <!-- The size leads, in its own column, so the groups line up by size. How many weapons
               a group has stands at the end of its row. -->
          <span class={['size', { none: !g.size }]}>{g.size ? `S${g.size}` : ''}</span>
          <span class="name">{g.name}</span>
          <span class="rdy">{g.ready}/{g.count}</span>
        </li>
      {/each}
    </ul>
    {#if countermeasures}
      <div class="cm">
        {#each w.countermeasures as cm (cm.kind)}
          <span class={{ low: cm.amount === 0 && ship, zero: cm.amount === 0 && !ship }}>{value(cm.kind)}<b>{cm.amount}</b></span>
        {/each}
        {#if hidden}<b class="more">+{hidden}</b>{/if}
      </div>
    {/if}
  </div>
{:else}
  <div class="none">{t('weapons.none')}</div>
{/if}

<style>
  .cm .more { margin-left: auto; font-size: var(--fs-l); line-height: 1; color: var(--muted); }
  .weapons { display: flex; flex-direction: column; gap: var(--u); min-height: 0; flex: 1; }
  .preset { display: flex; justify-content: space-between; gap: var(--u); font-size: var(--fs-s); font-weight: 500; }
  .count { font-family: var(--font-display); font-size: var(--fs-m); font-weight: 600; color: var(--muted); white-space: nowrap; }
  .count.all { color: var(--ok); }
  ul { list-style: none; margin: auto 0; padding: 0; display: flex; flex-direction: column; gap: calc(var(--u) * 1.2); overflow: hidden; }
  li { font-size: var(--fs-l); font-weight: 500; display: flex; align-items: center; gap: var(--u); white-space: nowrap; color: var(--muted); min-width: 0; }
  .name { overflow: hidden; text-overflow: ellipsis; min-width: 0; }
  .size {
    flex: none;
    min-width: 2.3em;
    text-align: center;
    font-family: var(--font-display);
    font-size: var(--fs-xl);
    font-weight: 700;
    line-height: 1.15;
    letter-spacing: 0.04em;
    border: 1px solid color-mix(in srgb, var(--muted) 45%, var(--panel));
    border-radius: calc(var(--radius) * 0.5);
    background: var(--raised);
    color: var(--text);
  }
  .size.none { border-color: transparent; background: none; }
  .rdy {
    flex: none;
    margin-left: auto;
    font-family: var(--font-display);
    font-size: var(--fs-xl);
    font-weight: 600;
    line-height: 1;
    font-variant-numeric: tabular-nums;
  }
  .boxed ul { display: grid; grid-template-columns: repeat(var(--cols), minmax(0, 1fr)); gap: var(--u); }
  .boxed li {
    padding: calc(var(--u) * 1.2) calc(var(--u) * 1.8);
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.6);
    background: var(--raised);
  }
  .boxed .ready .rdy { color: var(--ok); }
  .boxed .partial .rdy { color: var(--warn); }
  /* The bar has room for few rows: the list keeps the smaller type there. */
  :global([data-layout='bar']) li { font-size: var(--fs-m); }
  .dot { width: 0.6em; height: 0.6em; border-radius: 50%; background: var(--dim); flex: none; }
  .ready { color: var(--text); }
  .ready .dot { background: var(--ok); }
  .partial { color: var(--text); }
  .partial .dot { background: var(--warn); }
  .partial .rdy { color: var(--warn); }
  .off .dot { background: var(--crit); }
  .out { opacity: 0.5; }
  .cm {
    display: flex;
    gap: calc(var(--u) * 3);
    padding-top: var(--u);
    border-top: 1px solid var(--line);
    font-family: var(--font-display);
    font-size: var(--fs-s);
    font-weight: 600;
    letter-spacing: 0.06em;
    color: var(--muted);
  }
  .cm span { display: flex; align-items: baseline; gap: 0.4em; }
  .cm b { font-size: var(--fs-xl); color: var(--text); font-variant-numeric: tabular-nums; }
  .low b { color: var(--crit); }
  .zero b { color: var(--dim); }
  /* High bars: the rows share the height, between a finger-sized and a large one. */
  :global([data-tall='true']) .boxed ul { flex: 1; min-height: 0; margin: 0; grid-auto-rows: minmax(calc(var(--fs) * 2.1), calc(var(--fs) * 3.8)); }
  :global([data-tall='true']) .boxed li { padding-block: 0; }
  :global([data-tall='true']) .boxed .size { font-size: calc(var(--fs) * 1.6); line-height: 1.2; }
  :global([data-tall='true']) .boxed .rdy { font-size: calc(var(--fs) * 1.6); }
  :global([data-tall='true']) .cm { padding-top: calc(var(--u) * 0.2); }
  .none { color: var(--dim); font-size: var(--fs-s); }
  :global([data-hand='true']) .boxed ul { margin: 0; gap: 6px; }
  :global([data-hand='true']) .boxed li { min-height: 40px; padding: 4px 10px; font-size: 15px; white-space: normal; line-height: 1.15; border-radius: 8px; }
  :global([data-hand='true']) .size { min-width: 0; font-size: 22px; font-weight: 600; line-height: 1; letter-spacing: 0; color: var(--text); border: 0; background: none; }
  :global([data-hand='true']) .rdy { font-size: 24px; }
  :global([data-tablet='true']) .boxed ul { flex: 1; min-height: 0; grid-auto-rows: minmax(calc(var(--px) * 40), calc(var(--px) * 64)); align-content: center; }
  :global([data-tablet='true']) .boxed li { font-size: var(--fs); }
  :global([data-tablet='true']) .cm { padding-top: 2px; }
  /* A high place: larger rows. */
  @container slot (min-height: 380px) {
    :global([data-tablet='true']) .boxed ul { grid-auto-rows: minmax(calc(var(--px) * 40), calc(var(--px) * 100)); }
    :global([data-tablet='true']) .boxed li { font-size: calc(var(--fs) * 1.12); }
  }
  /* A low place with switches below: flat rows. */
  @container slot (max-height: 290px) {
    :global([data-tablet='true']) .boxed:has(+ :global(.t-keys)) ul { grid-auto-rows: calc(var(--px) * 34); gap: calc(var(--px) * 5); }
    :global([data-tablet='true']) .boxed:has(+ :global(.t-keys)) li { padding-block: 0; line-height: 1; min-height: 0; }
    :global([data-tablet='true']) .boxed:has(+ :global(.t-keys)) .cm { line-height: 1; padding-top: calc(var(--px) * 4); }
  }
  :global([data-hand='true']) li:not(.ready, .partial) .size { color: inherit; }
  :global([data-tablet='true']) .size { font-size: calc(var(--fs) * 1.5); }
</style>
