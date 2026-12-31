<script lang="ts">
  // A horizontal bar for a ratio or gauge field, with the catalog text beside it. Hydrogen is ice
  // blue wherever it shows. `plain`: only the bar has the tone, not the number.
  import { telemetry, NO_DATA } from '../lib/telemetry.svelte';
  import { clamp01 } from '../lib/format';
  import { fieldLabel, value } from '../lib/i18n/index.svelte';

  let {
    id,
    label,
    tone = id === 'h2_fuel' ? 'ice' : 'accent',
    plain = false,
    size = 'm',
  }: { id: string; label?: string; tone?: 'accent' | 'info' | 'ice'; plain?: boolean; size?: 'm' | 'l' | 'xl' } = $props();

  const reading = $derived(telemetry.field(id));
  const def = $derived(telemetry.def(id));
  const fraction = $derived.by(() => {
    const v = reading?.value;
    if (v === undefined) return 0;
    if (reading?.max) return clamp01(v / reading.max);
    return clamp01(def?.unit === '%' ? v / 100 : v);
  });
</script>

<div class={["meter", reading?.level, `tone-${tone}`, `size-${size}`, { empty: !reading, plain }]}>
  <div class="head">
    <span class="label">{label ?? fieldLabel(def, id)}</span>
    <span class="value">{value(reading?.text) ?? NO_DATA}</span>
  </div>
  <div class="track"><div class="fill" style:width="{fraction * 100}%"></div></div>
</div>

<style>
  .meter { display: flex; flex-direction: column; gap: calc(var(--u) * 0.6); min-width: 0; }
  .head { display: flex; justify-content: space-between; gap: var(--u); line-height: 1.1; }
  .head { align-items: baseline; }
  .label {
    font-family: var(--font-display);
    font-size: var(--fs-s);
    font-weight: 600;
    color: var(--muted);
    letter-spacing: 0.06em;
    white-space: nowrap;
  }
  .value {
    font-family: var(--font-display);
    font-size: var(--fs-m);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .size-l .label { font-family: var(--font-body); font-size: var(--fs-m); font-weight: 500; color: var(--text); letter-spacing: 0; }
  .size-l .value { font-size: var(--fs-xl); }
  :global([data-tall='true']) .size-m .value { font-size: var(--fs-l); line-height: 1; }
  /* xl: a small label and a big value, for panels with few bars. */
  .size-xl .head { align-items: flex-end; }
  .size-xl .value { font-size: var(--fs-xl); line-height: 1; }
  .size-xl .track { height: calc(var(--bar) * 1.2); }
  .track {
    height: var(--bar);
    background: var(--track);
    border-radius: calc(var(--bar) / 2);
    overflow: hidden;
  }
  .fill {
    height: 100%;
    background: var(--fill, var(--accent));
    border-radius: inherit;
    transition: width 120ms linear;
  }
  .tone-info { --fill: var(--info); }
  .tone-info:not(.plain) .value { color: var(--info); }
  .tone-ice { --fill: var(--ice); }
  .empty .value { color: var(--dim); }
  .warning .fill { background: var(--warn); }
  .danger .fill { background: var(--danger); }
  .critical .fill { background: var(--crit); animation: blink 0.8s steps(2) infinite; }
  .warning .value { color: var(--warn); }
  .danger .value, .critical .value { color: var(--danger); }
  :global([data-hand='true']) .meter { gap: 4px; }
  :global([data-hand='true']) .label { letter-spacing: 0.03em; text-transform: uppercase; }
  :global([data-hand='true']) .size-xl .value { font-size: var(--value, 28px); line-height: 0.92; }
  :global([data-hand='true']) .size-xl .label { line-height: 1; }
  :global([data-hand='true']) .track { height: 6px; background: var(--bg); }
  :global([data-tablet='true']) .size-m .value { font-size: var(--fs-l); line-height: 1; }
  :global([data-tablet='true']) .size-xl .value { font-size: calc(var(--fs) * 1.7); line-height: 1; }
  @container slot (min-height: 440px) {
    :global([data-tablet='true']) .size-xl .value { font-size: calc(var(--fs) * 2.2); }
    :global([data-tablet='true']) .size-xl { --bar: 9px; }
  }
</style>
