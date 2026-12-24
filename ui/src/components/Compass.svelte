<script lang="ts">
  // A heading tape: the scale slides under a fixed pointer, like the compass on a HUD.
  // Ticks every 5°, longer every 10°, labels every 30° with the cardinal points as letters.
  import { telemetry, NO_DATA } from '../lib/telemetry.svelte';
  import { fieldLabel, fieldLongLabel, t } from '../lib/i18n/index.svelte';
  import { planetBelow } from '../lib/format';

  /** Degrees visible on each side of the pointer. */
  const SPAN = 50;
  const CARDINALS = { 0: 'compass.n', 90: 'compass.e', 180: 'compass.s', 270: 'compass.w' } as const;

  const reading = $derived(telemetry.field('heading'));
  const def = $derived(telemetry.def('heading'));
  // Without a planet below the game keeps the last heading: nothing to show.
  const heading = $derived(planetBelow(telemetry.snap) ? reading?.value : undefined);

  const ticks = $derived.by(() => {
    if (heading === undefined || !Number.isFinite(heading)) return [];
    const out = [];
    for (let d = Math.ceil((heading - SPAN) / 5) * 5; d <= heading + SPAN; d += 5) {
      const deg = ((d % 360) + 360) % 360;
      const cardinal = CARDINALS[deg as keyof typeof CARDINALS];
      out.push({
        d,
        x: 50 + ((d - heading) / SPAN) * 50,
        major: deg % 10 === 0,
        cardinal,
        label: cardinal ? t(cardinal) : deg % 30 === 0 ? String(deg) : null,
      });
    }
    return out;
  });

  // Aviation style: three digits, whole degrees ("007°").
  const shown = $derived(
    heading === undefined || !Number.isFinite(heading)
      ? NO_DATA
      : `${String(((Math.round(heading) % 360) + 360) % 360).padStart(3, '0')}°`,
  );
</script>

<div class={['compass', { empty: !ticks.length }]} title={fieldLongLabel(def, 'heading')}>
  <div class="head">
    <span class="label">{fieldLabel(def, 'heading')}</span>
    <span class="hdg">{shown}</span>
  </div>
  <div class="tape">
    {#each ticks as tick (tick.d)}
      <span class={['tick', { major: tick.major, cardinal: tick.cardinal }]} style:left="{tick.x}%">
        {#if tick.label}<span class="mark">{tick.label}</span>{/if}
      </span>
    {/each}
    <span class="pointer"></span>
  </div>
</div>

<style>
  .compass { display: flex; flex-direction: column; gap: calc(var(--u) * 0.4); min-width: 0; }
  .head {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: baseline;
    line-height: 1.05;
  }
  .label {
    font-family: var(--font-display);
    font-size: var(--fs-s);
    font-weight: 600;
    color: var(--muted);
    letter-spacing: 0.06em;
  }
  .hdg {
    font-family: var(--font-display);
    font-size: var(--fs-l);
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    color: var(--accent-text);
    padding: 0 calc(var(--u) * 0.8);
    border: 1px solid color-mix(in srgb, var(--accent) 55%, var(--panel));
    border-radius: calc(var(--u) * 0.4);
    background: color-mix(in srgb, var(--accent) 12%, var(--panel));
  }
  .tape {
    position: relative;
    height: calc(var(--fs) * 2.3);
    background: var(--raised);
    border-radius: calc(var(--u) * 0.4);
    overflow: hidden;
    /* The scale fades out at both ends. */
    mask-image: linear-gradient(90deg, transparent, #000 14%, #000 86%, transparent);
  }
  .tick {
    position: absolute;
    top: 0;
    width: 1px;
    height: calc(var(--fs) * 0.45);
    background: var(--dim);
    transform: translateX(-50%);
  }
  .tick.major { height: calc(var(--fs) * 0.8); background: var(--muted); }
  .tick.cardinal { width: 2px; background: var(--accent-text); }
  .mark {
    position: absolute;
    top: calc(var(--fs) * 0.9);
    left: 50%;
    transform: translateX(-50%);
    font-family: var(--font-display);
    font-size: var(--fs-s);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    color: var(--muted);
    white-space: nowrap;
  }
  .cardinal .mark { font-size: var(--fs-m); font-weight: 700; color: var(--accent-text); top: calc(var(--fs) * 0.8); }
  /* The fixed pointer: a notch from the top and a line through the scale. */
  .pointer {
    position: absolute;
    left: 50%;
    top: 0;
    bottom: 0;
    width: 2px;
    background: var(--accent);
    transform: translateX(-50%);
  }
  .pointer::before {
    content: '';
    position: absolute;
    left: 50%;
    top: 0;
    transform: translateX(-50%);
    border: calc(var(--u) * 0.7) solid transparent;
    border-top-color: var(--accent);
    border-bottom: 0;
  }
  .empty .hdg { color: var(--dim); border-color: var(--line); background: none; }
  .empty .pointer { background: var(--dim); }
  .empty .pointer::before { border-top-color: var(--dim); }
  :global([data-tablet='true']) .tape { height: calc(var(--fs) * 2); }
</style>
