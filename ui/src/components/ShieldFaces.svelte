<script lang="ts">
  // The ship's shield around a silhouette, in the layout the game reports:
  // 1 face = a bubble (one closed ring), 2 = front/back, 4 = front/back/left/right.
  // A ship with shields but no face values (only the overall level) gets the closed ring too;
  // the dashed ring means: no shield at all.
  // The thin ring inside it is the hull, emptying like a clock's hand from the top.
  import { NO_DATA, telemetry } from '../lib/telemetry.svelte';
  import { clamp01, percent } from '../lib/format';
  import { fieldLabel, t } from '../lib/i18n/index.svelte';

  // `labels`: each side with its own value around the ring, instead of the overall level below it. `large`: panels with room for a large ring.
  // `hull`: also the hull's number, where no bar beside the ring shows it.
  let { labels = false, large = false, hull: hullText = false }: { labels?: boolean; large?: boolean; hull?: boolean } = $props();

  const faces = $derived(telemetry.snap?.data.vehicle?.shield_faces ?? []);
  const level = $derived(telemetry.field('shields'));
  const levelDef = $derived(telemetry.def('shields'));
  const overall = $derived.by(() => {
    const v = level?.value;
    if (v === undefined) return undefined;
    if (level?.max) return clamp01(v / level.max);
    return clamp01(levelDef?.unit === '%' ? v / 100 : v);
  });
  const hull = $derived(telemetry.field('hull'));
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

{#snippet side(i: number, area: string, name: string, named = false)}
  {const v = $derived(clamp01(shown[i]))}
  <!-- Where it stands says which side it is; the name is for the tooltip and screen readers. -->
  <div class={['side', area, { weak: v < 0.5, crit: v < 0.25 }]} role="img" title={name} aria-label="{name} {percent(v)}">
    {#if named}<span class="name">{name}</span>{/if}<span class="v">{percent(v)}</span>
  </div>
{/snippet}

<div class={['shields', { labels, large }]}>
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
    {#if hull?.value !== undefined}
      <circle class="hull-track" cx="50" cy="50" r="34" />
      <circle class={['hull', hull.level]} cx="50" cy="50" r="34" pathLength="100" stroke-dasharray="{clamp01(hull.value / 100) * 100} 100" transform="rotate(-90 50 50)" />
    {/if}
    <path class="ship" d="M50 22 L55 38 L68 52 L68 62 L56 60 L54 72 L46 72 L44 60 L32 62 L32 52 L45 38 Z" />
  </svg>
  {#if !labels}
    <div class="figures">
      <div>
        {#if hullText}<span class="name">{fieldLabel(levelDef, 'shields')}</span>{/if}
        <span class={['pct', level?.level]}>{level?.text ?? NO_DATA}</span>
      </div>
      {#if hullText}
        <div>
          <span class="name">{fieldLabel(telemetry.def('hull'), 'hull')}</span>
          <span class={['pct', 'hullv', hull?.level]}>{hull?.text ?? NO_DATA}</span>
        </div>
      {/if}
    </div>
  {:else if shown.length >= 2}
    {@render side(0, 'front', t('shield.front'))}
    {@render side(1, 'back', t('shield.back'))}
    {#if shown.length >= 4}
      {@render side(2, 'left', t('shield.left'))}
      {@render side(3, 'right', t('shield.right'))}
    {/if}
  {:else if shown.length}
    <!-- One bubble has no sides; its level stands in their place. -->
    {@render side(0, 'back', fieldLabel(levelDef, 'shields'), true)}
  {/if}
  {#if labels && hullText}
    <div class="corner">
      <span class="name">{fieldLabel(telemetry.def('hull'), 'hull')}</span>
      <span class={['v', 'hullv', hull?.level]}>{hull?.text ?? NO_DATA}</span>
    </div>
  {/if}
</div>

<style>
  .shields { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: calc(var(--u) * 0.5); min-height: 0; flex: 1; }
  svg { flex: 1; min-height: 0; width: 100%; max-height: calc(var(--fs) * 13); }
  /* Fixed rows and columns: no value moves the ring. */
  .labels {
    display: grid;
    grid-template: 'a front b' auto 'left ring right' minmax(0, 1fr) 'c back d' auto / minmax(0, 1fr) auto minmax(0, 1fr);
    gap: calc(var(--u) * 0.6) calc(var(--u) * 1.5);
  }
  :global([data-tall='true']) .labels svg { max-height: calc(var(--fs) * 16); }
  :global([data-tall='true']) .large svg { max-height: calc(var(--fs) * 20); }
  .labels svg { grid-area: ring; width: auto; height: 100%; aspect-ratio: 1; justify-self: center; }
  .side {
    display: flex;
    align-items: baseline;
    justify-content: center;
    gap: 0.5em;
    padding: 0 calc(var(--u) * 1.4);
    border: 1px solid transparent;
    border-radius: calc(var(--radius) * 0.6);
    line-height: 1.15;
    white-space: nowrap;
    color: var(--info);
  }
  .front { grid-area: front; justify-self: center; }
  .back { grid-area: back; justify-self: center; }
  .left { grid-area: left; place-self: center end; }
  .right { grid-area: right; place-self: center start; }
  .left, .right { flex-direction: column; gap: 0; }
  .left { align-items: flex-end; }
  .right { align-items: flex-start; }
  .name { font-family: var(--font-display); font-size: var(--fs-s); font-weight: 600; letter-spacing: 0.06em; text-transform: uppercase; color: var(--muted); }
  .v { font-family: var(--font-display); font-size: calc(var(--fs) * 1.6); font-weight: 600; font-variant-numeric: tabular-nums; }
  /* A weak side is what the crew has to tell the pilot. */
  .weak { --c: var(--warn); color: var(--c); border-color: var(--c); background: color-mix(in srgb, var(--c) 16%, var(--panel)); }
  .weak.crit { --c: var(--crit); }
  .weak .name { color: inherit; }
  .hull-track, .hull { fill: none; stroke: var(--track); stroke-width: 3; }
  .hull { stroke: var(--accent); }
  .hull.warning { stroke: var(--warn); }
  .hull.danger { stroke: var(--danger); }
  .hull.critical { stroke: var(--crit); }
  .ship { fill: color-mix(in srgb, var(--muted) 70%, var(--panel)); }
  .pct { font-family: var(--font-display); font-size: calc(var(--fs) * 2.4); font-weight: 600; font-variant-numeric: tabular-nums; line-height: 1; }
  .figures { display: flex; gap: calc(var(--u) * 4); text-align: center; }
  .figures > div, .corner { display: flex; flex-direction: column; line-height: 1.15; }
  /* The corner below the left side: beside the ring, so it takes none of its height. */
  .corner { grid-area: 2 / 1 / 4 / 2; place-self: end start; white-space: nowrap; }
  .hullv { color: var(--accent); }
  .warning { color: var(--warn); }
  .danger, .critical { color: var(--danger); }
  :global([data-hand='true']) .labels { grid-template: 'a front b' auto 'left ring right' auto 'c back d' auto / minmax(0, 1fr) auto minmax(0, 1fr); align-content: center; gap: 4px 2px; }
  :global([data-hand='true']) .labels svg { width: var(--ring, 96px); height: var(--ring, 96px); max-height: none; }
  :global([data-hand='true']) .side { padding: 0 3px; gap: 4px; }
  :global([data-hand='true']) .name { letter-spacing: 0; }
  :global([data-hand='true']) .v { font-size: var(--side, 15px); line-height: 1.1; }
</style>
