<script lang="ts">
  // The ship's shield around a silhouette, in the layout the game reports:
  // 1 face = a bubble (one closed ring), 2 = front/back, 4 = front/back/left/right.
  // A ship with shields but no face values (only the overall level) gets the closed ring too;
  // the dashed ring means: no shield at all.
  import { telemetry } from '../lib/telemetry.svelte';
  import { clamp01 } from '../lib/format';

  const faces = $derived(telemetry.snap?.data.vehicle?.shield_faces ?? []);
  const level = $derived(telemetry.field('shields'));
  const levelDef = $derived(telemetry.def('shields'));
  const overall = $derived.by(() => {
    const v = level?.value;
    if (v === undefined) return undefined;
    if (level?.max) return clamp01(v / level.max);
    return clamp01(levelDef?.unit === '%' ? v / 100 : v);
  });
  // Faces to draw: the game's, or the overall level as one bubble.
  const shown = $derived(faces.length ? faces : overall !== undefined ? [overall] : []);

  const color = (v: number) => (v < 0.25 ? 'var(--crit)' : v < 0.5 ? 'var(--warn)' : 'var(--info)');
  const o = (v: number) => 0.3 + 0.7 * clamp01(v);

  // An arc of the ring (radius 42 around 50,50) centred on `at` degrees (0 = front/up), `span` wide.
  function arc(at: number, span: number): string {
    const r = 42;
    const p = (deg: number) => {
      const a = ((deg - 90) * Math.PI) / 180;
      return `${(50 + r * Math.cos(a)).toFixed(2)} ${(50 + r * Math.sin(a)).toFixed(2)}`;
    };
    return `M${p(at - span / 2)} A${r} ${r} 0 0 1 ${p(at + span / 2)}`;
  }
  // Game order: front, back, left, right.
  const FOUR = [
    [0, 78],
    [180, 78],
    [270, 78],
    [90, 78],
  ];
  const TWO = [
    [0, 168],
    [180, 168],
  ];
</script>

<div class="shields">
  <svg viewBox="0 0 100 100" aria-label="shield">
    {#if shown.length === 1}
      <circle cx="50" cy="50" r="42" fill="none" stroke={color(shown[0])} stroke-opacity={o(shown[0])} stroke-width="5" />
    {:else if shown.length >= 2}
      {#each shown.length >= 4 ? FOUR : TWO as [at, span], i (i)}
        <path d={arc(at, span)} fill="none" stroke={color(shown[i])} stroke-opacity={o(shown[i])} stroke-width="6" stroke-linecap="round" />
      {/each}
    {:else}
      <circle cx="50" cy="50" r="42" fill="none" stroke="var(--dim)" stroke-dasharray="4 6" stroke-width="2.5" />
    {/if}
    <path class="ship" d="M50 22 L55 38 L68 52 L68 62 L56 60 L54 72 L46 72 L44 60 L32 62 L32 52 L45 38 Z" />
  </svg>
  <span class={['pct', level?.level]}>{level?.text ?? '—'}</span>
</div>

<style>
  .shields { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: calc(var(--u) * 0.5); min-height: 0; flex: 1; }
  svg { flex: 1; min-height: 0; width: 100%; max-height: calc(var(--fs) * 13); }
  .ship { fill: color-mix(in srgb, var(--muted) 70%, var(--panel)); }
  .pct { font-family: var(--font-display); font-size: calc(var(--fs) * 2.4); font-weight: 600; font-variant-numeric: tabular-nums; line-height: 1; }
  .warning { color: var(--warn); }
  .danger, .critical { color: var(--danger); }
</style>
