<script lang="ts">
  // One catalog field: label and the catalog's text. `size` picks the number size; a unit after
  // the number ("362.7 km/h") is set smaller, so the figure itself reads at a glance.
  import { telemetry, NO_DATA } from '../lib/telemetry.svelte';
  import { fieldLabel, fieldLongLabel, value } from '../lib/i18n/index.svelte';
  import { shortAltitude, shortAmount, shortSpeed } from '../lib/format';

  let {
    id,
    label,
    size = 'm',
    short = false,
  }: {
    id: string;
    label?: string;
    size?: 's' | 'm' | 'l' | 'xl';
    /** Large amounts as "8.13M"; the full number is in the tooltip and on the data screen. */
    short?: boolean;
  } = $props();

  const reading = $derived(telemetry.field(id));
  const def = $derived(telemetry.def(id));
  const full = $derived(value(reading?.text) ?? NO_DATA);
  const amount = $derived(
    id === 'speed' ? shortSpeed(reading) : id === 'radar_alt' ? shortAltitude(reading) : short ? shortAmount(reading?.value) : null,
  );
  const text = $derived(amount ?? full);
  // "362.7 km/h" → 362.7 + km/h, "518.0M km/h" too; "273.5°" and words stay whole.
  const parts = $derived(/^([-+−]?[\d.,]+[KM]?)\s+(\S.*)$/.exec(text));
</script>

<div class={["readout", `size-${size}`, reading?.level, { empty: !reading }]} title={amount ? `${fieldLongLabel(def, id)}: ${full}` : fieldLongLabel(def, id)}>
  <span class="label">{label ?? fieldLabel(def, id)}</span>
  {#if parts}
    <span class="value">{parts[1]}<span class="unit">{parts[2]}</span></span>
  {:else}
    <span class="value">{text}</span>
  {/if}
</div>

<style>
  .readout {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 1.05;
  }
  .label {
    font-family: var(--font-display);
    font-size: var(--fs-s);
    font-weight: 600;
    color: var(--muted);
    letter-spacing: 0.06em;
    white-space: nowrap;
  }
  :global([data-tall='true']) .label { text-transform: uppercase; }
  .value {
    font-family: var(--font-display);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    color: var(--text);
  }
  .unit { font-size: 0.55em; margin-left: 0.2em; color: var(--muted); font-weight: 500; }
  .size-s .value { font-size: var(--fs-l); }
  .size-m .value { font-size: calc(var(--fs) * 1.8); }
  .size-l .value { font-size: calc(var(--fs) * 2.4); }
  .size-xl .value { font-size: var(--fs-hero); font-weight: 700; letter-spacing: -0.01em; }
  .size-xl .unit { font-size: 0.4em; }
  .empty .value { color: var(--dim); }
  .warning .value { color: var(--warn); }
  .danger .value { color: var(--danger); }
  .critical .value { color: var(--crit); animation: blink 0.8s steps(2) infinite; }
  :global([data-hand='true']) .label { letter-spacing: 0.03em; text-transform: uppercase; }
  :global([data-hand='true']) .size-m .value, :global([data-hand='true']) .size-l .value { font-size: var(--value, 28px); }
  :global([data-hand='true']) .size-xl .value { font-size: var(--big, 48px); font-weight: 600; line-height: 1; }
  :global([data-hand='true']) .unit { font-size: 15px; }
  :global([data-tablet='true']) .size-l .value { font-size: calc(var(--fs) * 1.6); }
  :global([data-tablet='true']) .size-xl .value { font-size: calc(var(--fs) * 3.4); }
  :global([data-tablet='true']) .size-xl .label { display: none; }
  :global([data-tablet='true']) .unit { font-size: max(14px, 0.55em); }
</style>
