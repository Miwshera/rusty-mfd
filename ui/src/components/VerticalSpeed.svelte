<script lang="ts">
  // Rate of climb or descent: the catalog's figure with an arrow, beside a small centre-zero
  // gauge that rises for a climb and falls for a descent. The gauge is non-linear, so a gentle
  // 2 m/s landing descent shows as clearly as a 100 m/s climb out of atmosphere.
  import { telemetry, NO_DATA } from '../lib/telemetry.svelte';
  import { fieldLabel, fieldLongLabel, value } from '../lib/i18n/index.svelte';
  import { planetBelow } from '../lib/format';

  let { size = 'l' }: { size?: 'm' | 'l' } = $props();

  /** m/s at which the gauge is full. */
  const FULL = 100;
  /** Below this, level flight (the catalog's dead band). */
  const LEVEL = 0.05;

  const reading = $derived(telemetry.field('vsi'));
  const def = $derived(telemetry.def('vsi'));
  // Climbing needs a planet to climb from: in open space the game reports a stale 0.
  const planet = $derived(planetBelow(telemetry.snap));
  const v = $derived(planet && reading?.value !== undefined && Number.isFinite(reading.value) ? reading.value : undefined);
  const dir = $derived(v === undefined || Math.abs(v) < LEVEL ? 'level' : v > 0 ? 'up' : 'down');
  // Square root: small rates take visible room, large ones still fit.
  const fraction = $derived(v === undefined ? 0 : Math.min(1, Math.sqrt(Math.abs(v) / FULL)));
  const text = $derived((planet ? value(reading?.text) : undefined) ?? NO_DATA);
  const parts = $derived(/^([-+−]?)([\d.,]+)\s+(\S.*)$/.exec(text));
</script>

<div class={['vsi', `size-${size}`, dir, { empty: v === undefined }]} title={fieldLongLabel(def, 'vsi')}>
  <div class="gauge" aria-hidden="true">
    <div class="fill" style:height="{fraction * 50}%"></div>
    <div class="zero"></div>
  </div>
  <div class="read">
    <span class="label">{fieldLabel(def, 'vsi')}</span>
    {#if parts}
      <span class="value"><span class="arrow">{dir === 'up' ? '▲' : dir === 'down' ? '▼' : ''}</span>{parts[2]}<span class="unit">{parts[3]}</span></span>
    {:else}
      <span class="value">{text}</span>
    {/if}
  </div>
</div>

<style>
  .vsi { display: flex; gap: calc(var(--u) * 0.8); align-items: stretch; min-width: 0; line-height: 1.05; }
  .gauge {
    position: relative;
    flex: none;
    width: calc(var(--u) * 0.9);
    background: var(--track);
    border-radius: calc(var(--u) * 0.45);
    overflow: hidden;
  }
  .fill {
    position: absolute;
    left: 0;
    right: 0;
    background: var(--info);
    transition: height 120ms linear;
  }
  .up .fill { bottom: 50%; }
  .down .fill { top: 50%; background: var(--accent); }
  .zero { position: absolute; left: 0; right: 0; top: calc(50% - 1px); height: 2px; background: var(--muted); }
  .read { display: flex; flex-direction: column; min-width: 0; }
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
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .size-m .value { font-size: calc(var(--fs) * 1.8); }
  .size-l .value { font-size: calc(var(--fs) * 2.4); }
  .arrow { font-size: 0.5em; vertical-align: 0.3em; margin-right: 0.15em; }
  .up .arrow { color: var(--info); }
  .down .arrow { color: var(--accent-text); }
  .unit { font-size: 0.55em; color: var(--muted); margin-left: 0.2em; font-weight: 500; }
  .empty .value { color: var(--dim); }
  :global([data-hand='true']) .value { font-size: 28px; }
  :global([data-hand='true']) .unit { font-size: 15px; }
  :global([data-tablet='true']) .value { font-size: calc(var(--fs) * 1.6); }
  :global([data-tablet='true']) .unit { font-size: max(14px, 0.55em); }
  :global([data-tablet='true']) .arrow { font-size: max(14px, 0.5em); vertical-align: 0.15em; }
</style>
