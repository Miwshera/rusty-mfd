<script lang="ts">
  import { telemetry } from '../lib/telemetry.svelte';
  import { t } from '../lib/i18n/index.svelte';

  let { max = 8 }: { max?: number } = $props();
  const w = $derived(telemetry.snap?.data.weapons);
</script>

{#if w}
  <div class="weapons">
    <div class="preset"><span>{w.preset_name || t('weapons.preset', { n: w.preset_index + 1 })}</span>
      <span class="count">{t('weapons.ready', { ready: telemetry.text('wpn_ready_count'), total: telemetry.text('wpn_total_count') })}</span></div>
    <ul>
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
          {#if g.count > 1}<span class="n">{g.count}×</span>{/if}
          <span class="name">{g.name}</span>
          {#if g.size}<span class="size">S{g.size}</span>{/if}
          {#if g.count > 1 && w.groups.length > 1}<span class="rdy">{g.ready}/{g.count}</span>{/if}
        </li>
      {/each}
    </ul>
    <div class="cm">
      {#each w.countermeasures as cm (cm.kind)}
        <span class={{ low: cm.amount === 0 }}>{cm.kind} <b>{cm.amount}</b></span>
      {/each}
    </div>
  </div>
{:else}
  <div class="none">{t('weapons.none')}</div>
{/if}

<style>
  .weapons { display: flex; flex-direction: column; gap: var(--u); min-height: 0; }
  .preset { display: flex; justify-content: space-between; font-size: var(--fs-s); font-weight: 600; }
  .count { color: var(--muted); font-weight: 400; }
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: calc(var(--u) * 0.5); overflow: hidden; }
  li { font-size: var(--fs-s); display: flex; align-items: center; gap: var(--u); white-space: nowrap; color: var(--muted); min-width: 0; }
  .n { flex: none; font-variant-numeric: tabular-nums; }
  .name { overflow: hidden; text-overflow: ellipsis; min-width: 0; }
  .size {
    flex: none;
    font-size: var(--fs-xs);
    padding: 0 0.4em;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    color: var(--muted);
  }
  .rdy { flex: none; margin-left: auto; font-variant-numeric: tabular-nums; }
  .dot { width: 0.6em; height: 0.6em; border-radius: 50%; background: var(--dim); flex: none; }
  .ready { color: var(--text); }
  .ready .dot { background: var(--ok); }
  .partial { color: var(--text); }
  .partial .dot { background: var(--warn); }
  .partial .rdy { color: var(--warn); }
  .off .dot { background: var(--crit); }
  .out { opacity: 0.5; }
  .cm { display: flex; gap: calc(var(--u) * 2); font-size: var(--fs-s); color: var(--muted); }
  .cm b { color: var(--text); }
  .low b { color: var(--crit); }
  .none { color: var(--dim); font-size: var(--fs-s); }
</style>
