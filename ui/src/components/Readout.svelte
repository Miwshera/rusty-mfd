<script lang="ts">
  // One catalog field: label and the catalog's text. `size` picks the number size.
  import { telemetry, NO_DATA } from '../lib/telemetry.svelte';
  import { fieldLabel, fieldLongLabel, value } from '../lib/i18n/index.svelte';

  let {
    id,
    label,
    size = 'm',
  }: { id: string; label?: string; size?: 's' | 'm' | 'l' | 'xl' } = $props();

  const reading = $derived(telemetry.field(id));
  const def = $derived(telemetry.def(id));
</script>

<div class={["readout", `size-${size}`, reading?.level, { empty: !reading }]} title={fieldLongLabel(def, id)}>
  <span class="label">{label ?? fieldLabel(def, id)}</span>
  <span class="value">{value(reading?.text) ?? NO_DATA}</span>
</div>

<style>
  .readout {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 1.1;
  }
  .label {
    font-size: var(--fs-xs);
    color: var(--muted);
    letter-spacing: 0.08em;
    white-space: nowrap;
  }
  .value {
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    color: var(--text);
  }
  .size-s .value { font-size: var(--fs-m); }
  .size-m .value { font-size: var(--fs-l); }
  .size-l .value { font-size: var(--fs-xl); font-weight: 600; }
  .size-xl .value { font-size: var(--fs-xxl); font-weight: 600; }
  .empty .value { color: var(--dim); }
  .warning .value { color: var(--warn); }
  .danger .value { color: var(--danger); }
  .critical .value { color: var(--crit); animation: blink 0.8s steps(2) infinite; }
</style>
