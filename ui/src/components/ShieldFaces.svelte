<script lang="ts">
  // The ship's shield around a silhouette, in the layout the game reports:
  // 1 face = a bubble (one closed ring), 2 = front/back, 4 = front/back/left/right.
  // A ship with shields but no face values (only the overall level) gets the closed ring too;
  // the dashed ring means: no shield at all.
  // The thin ring inside it is the hull. Where the numbers have room (`hull`), the hull's ring is open at the
  // bottom and the bubble's at the top, each with its number in the opening.
  import { NO_DATA, telemetry } from '../lib/telemetry.svelte';
  import { clamp01, percent } from '../lib/format';
  import { fieldLabel, t } from '../lib/i18n/index.svelte';

  // `labels`: each side with its own value around the ring, instead of the overall level below it. `large`: panels with room for a large ring.
  // `hull`: also the hull's number, in its ring, where no bar beside the ring shows it.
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

  // The game's data has no limits for the hull, so it shares those of the shields.
  const color = (v: number, fine = 'var(--info)') => (v < 0.25 ? 'var(--crit)' : v < 0.5 ? 'var(--warn)' : fine);
  const o = (v: number) => 0.3 + 0.7 * clamp01(v);

  // An arc around 50,50 centred on `at` degrees (0 = front/up), `span` wide.
  function arc(at: number, span: number, r = 42): string {
    const p = (deg: number) => {
      const a = ((deg - 90) * Math.PI) / 180;
      return `${(50 + r * Math.cos(a)).toFixed(2)} ${(50 + r * Math.sin(a)).toFixed(2)}`;
    };
    return `M${p(at - span / 2)} A${r} ${r} 0 ${span > 180 ? 1 : 0} 1 ${p(at + span / 2)}`;
  }
  // The open rings, wide enough for "100%" in the opening. Both empty against the clock.
  const BUBBLE = arc(180, 318);
  const HULL = arc(0, 318, 34);
  const bubble = $derived(hullText && shown.length === 1);
  const hullPart = $derived(clamp01((hull?.value ?? 0) / 100));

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

{#snippet side(i: number, area: string, name: string)}
  {const v = $derived(clamp01(shown[i]))}
  <!-- Where it stands says which side it is; the name is for the tooltip and screen readers. -->
  <div class={['side', area, { weak: v < 0.5, crit: v < 0.25 }]} role="img" title={name} aria-label="{name} {percent(v)}">
    <span class="v">{percent(v)}</span>
  </div>
{/snippet}

{#snippet empty(area: string)}
  <div class={['side', area]} aria-hidden="true"><span class="v">&nbsp;</span></div>
{/snippet}

<div class={['shields', { labels, large }]}>
  <svg viewBox="0 0 100 100" aria-label="shield">
    {#if bubble}
      <path class="track" d={BUBBLE} stroke-width="5" />
      <path d={BUBBLE} fill="none" stroke={color(shown[0])} stroke-width="5" pathLength="100" stroke-dasharray="{clamp01(shown[0]) * 100} 200" />
      <text class="num" x="50" y="8" fill={color(shown[0])}>{percent(clamp01(shown[0]))}</text>
    {:else if shown.length === 1}
      <circle cx="50" cy="50" r="42" fill="none" stroke={color(shown[0])} stroke-opacity={o(shown[0])} stroke-width="5" />
    {:else if shown.length >= 2}
      {#each shown.length >= 4 ? FOUR : TWO as [at, span], i (i)}
        <path d={arc(at, span)} fill="none" stroke={color(shown[i])} stroke-opacity={o(shown[i])} stroke-width="6" stroke-linecap="round" />
      {/each}
    {:else}
      <circle cx="50" cy="50" r="42" fill="none" stroke="var(--dim)" stroke-dasharray="4 6" stroke-width="2.5" />
    {/if}
    {#if hull?.value !== undefined}
      <!-- Green, not grey: grey means "off" everywhere else. -->
      <g class="hull" style:--c={color(hullPart, 'var(--ok)')}>
        {#if hullText}
          <path class="track" d={HULL} stroke-width="3" />
          <path class="level" d={HULL} pathLength="100" stroke-dasharray="{hullPart * 100} 200" />
          <text class="num" x="50" y="83.2">{hull.text}</text>
        {:else}
          <circle class="track" cx="50" cy="50" r="34" stroke-width="3" />
          <circle class="level" cx="50" cy="50" r="34" pathLength="100" stroke-dasharray="{hullPart * 100} 200" transform="rotate(-90 50 50)" />
        {/if}
      </g>
    {/if}
    <g class="ship" transform="translate(25 25) scale(0.5)">
      <path class="aim" d="M50 2 V10 M4 54 H12 M88 54 H96" />
      <path d="M50 10 L56 29 L84 67 L80 73 L57 62 L55 75 L61 82 L50 78 L39 82 L45 75 L43 62 L20 73 L16 67 L44 29 Z" />
      <path d="M50 21 L53 34 L50 42 L47 34 Z" />
    </g>
  </svg>
  {#if !labels}
    <!-- With the number in the ring the line stays, empty: the ring keeps its place on every ship. -->
    <span class={['pct', level?.level]} style:visibility={bubble ? 'hidden' : undefined}>{level?.text ?? NO_DATA}</span>
  {:else if shown.length >= 2}
    {@render side(0, 'front', t('shield.front'))}
    {@render side(1, 'back', t('shield.back'))}
    {#if shown.length >= 4}
      {@render side(2, 'left', t('shield.left'))}
      {@render side(3, 'right', t('shield.right'))}
    {/if}
  {:else if shown.length}
    <!-- One bubble has no sides: its level stands in the ring's opening, or above a ring too small for it.
         The empty rows keep the ring where it is with two or four sides. -->
    {#if bubble}{@render empty('front')}{:else}{@render side(0, 'front', fieldLabel(levelDef, 'shields'))}{/if}
    {@render empty('back')}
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
  .v { font-family: var(--font-display); font-size: calc(var(--fs) * 1.6); font-weight: 600; font-variant-numeric: tabular-nums; }
  /* A weak side is what the crew has to tell the pilot. */
  .weak { --c: var(--warn); color: var(--c); border-color: var(--c); background: color-mix(in srgb, var(--c) 16%, var(--panel)); }
  .weak.crit { --c: var(--crit); }
  .track { fill: none; stroke: var(--track); }
  .level { fill: none; stroke: var(--c); stroke-width: 3; }
  .num { font-family: var(--font-display); font-size: 10.5px; font-weight: 600; font-variant-numeric: tabular-nums; text-anchor: middle; dominant-baseline: central; }
  .hull .num { font-size: 8.5px; fill: var(--c); }
  .ship path { fill: color-mix(in srgb, var(--muted) 12%, transparent); stroke: var(--muted); stroke-width: 1.5; stroke-linejoin: round; }
  .ship .aim { fill: none; stroke-width: 1; opacity: 0.4; }
  .pct { color: var(--info); font-family: var(--font-display); font-size: calc(var(--fs) * 2.4); font-weight: 600; font-variant-numeric: tabular-nums; line-height: 1; }
  .warning { color: var(--warn); }
  .danger, .critical { color: var(--danger); }
  :global([data-hand='true']) .labels { grid-template: 'a front b' auto 'left ring right' auto 'c back d' auto / minmax(0, 1fr) auto minmax(0, 1fr); align-content: center; gap: 4px 2px; }
  :global([data-hand='true']) .labels svg { width: var(--ring, 96px); height: var(--ring, 96px); max-height: none; }
  :global([data-hand='true']) .side { padding: 0 3px; gap: 4px; }
  :global([data-hand='true']) .v { font-size: var(--side, 15px); line-height: 1.1; }
</style>
