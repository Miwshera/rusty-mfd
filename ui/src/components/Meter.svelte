<script lang="ts">
  // A horizontal bar for a ratio or gauge field, with the catalog text beside it.
  import { telemetry, NO_DATA } from '../lib/telemetry.svelte';
  import { clamp01 } from '../lib/format';
  import { fieldLabel, value } from '../lib/i18n/index.svelte';

  let { id, label }: { id: string; label?: string } = $props();

  const reading = $derived(telemetry.field(id));
  const def = $derived(telemetry.def(id));
  const fraction = $derived.by(() => {
    const v = reading?.value;
    if (v === undefined) return 0;
    if (reading?.max) return clamp01(v / reading.max);
    return clamp01(def?.unit === '%' ? v / 100 : v);
  });
</script>

<div class={["meter", reading?.level, { empty: !reading }]}>
  <div class="head">
    <span class="label">{label ?? fieldLabel(def, id)}</span>
    <span class="value">{value(reading?.text) ?? NO_DATA}</span>
  </div>
  <div class="track"><div class="fill" style:width="{fraction * 100}%"></div></div>
</div>

<style>
  .meter { display: flex; flex-direction: column; gap: calc(var(--u) * 0.6); min-width: 0; }
  .head { display: flex; justify-content: space-between; gap: var(--u); line-height: 1.1; }
  .label { font-size: var(--fs-xs); color: var(--muted); letter-spacing: 0.08em; white-space: nowrap; }
  .value { font-size: var(--fs-s); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .track {
    height: var(--bar);
    background: var(--track);
    border-radius: calc(var(--bar) / 2);
    overflow: hidden;
  }
  .fill {
    height: 100%;
    background: var(--accent);
    border-radius: inherit;
    transition: width 120ms linear;
  }
  .empty .value { color: var(--dim); }
  .warning .fill { background: var(--warn); }
  .danger .fill { background: var(--danger); }
  .critical .fill { background: var(--crit); animation: blink 0.8s steps(2) infinite; }
  .warning .value { color: var(--warn); }
  .danger .value, .critical .value { color: var(--danger); }
</style>
