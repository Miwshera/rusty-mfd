<script lang="ts">
  // Shield faces around a ship silhouette: front, back, left, right (as many as the ship has).
  import { telemetry } from '../lib/telemetry.svelte';
  import { clamp01 } from '../lib/format';

  const faces = $derived(telemetry.snap?.data.vehicle?.shield_faces ?? []);
  const level = $derived(telemetry.field('shields'));

  const color = (v: number) => (v < 0.25 ? 'var(--crit)' : v < 0.5 ? 'var(--warn)' : 'var(--info)');
  const o = (v: number) => 0.25 + 0.75 * clamp01(v);
</script>

<div class="shields">
  <svg viewBox="0 0 100 100" aria-label="shield faces">
    {#if faces.length === 1}
      <circle cx="50" cy="50" r="42" fill="none" stroke={color(faces[0])} stroke-opacity={o(faces[0])} stroke-width="6" />
    {:else if faces.length >= 2}
      <path d="M18 40 A40 40 0 0 1 82 40" fill="none" stroke={color(faces[0])} stroke-opacity={o(faces[0])} stroke-width="7" stroke-linecap="round" />
      <path d="M18 60 A40 40 0 0 0 82 60" fill="none" stroke={color(faces[1])} stroke-opacity={o(faces[1])} stroke-width="7" stroke-linecap="round" />
      {#if faces.length >= 4}
        <path d="M12 30 L12 70" stroke={color(faces[2])} stroke-opacity={o(faces[2])} stroke-width="7" stroke-linecap="round" />
        <path d="M88 30 L88 70" stroke={color(faces[3])} stroke-opacity={o(faces[3])} stroke-width="7" stroke-linecap="round" />
      {/if}
    {:else}
      <circle cx="50" cy="50" r="42" fill="none" stroke="var(--dim)" stroke-dasharray="4 6" stroke-width="3" />
    {/if}
    <path d="M50 24 L62 66 L50 60 L38 66 Z" fill="var(--muted)" />
  </svg>
  <span class="pct {level?.level ?? ''}">{level?.text ?? '—'}</span>
</div>

<style>
  .shields { display: flex; flex-direction: column; align-items: center; gap: calc(var(--u) * 0.5); min-height: 0; flex: 1; }
  svg { flex: 1; min-height: 0; width: 100%; max-height: calc(var(--fs-m) * 7); }
  .pct { font-size: var(--fs-l); font-variant-numeric: tabular-nums; }
  .warning { color: var(--warn); }
  .danger, .critical { color: var(--danger); }
</style>
