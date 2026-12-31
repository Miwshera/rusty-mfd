<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    title,
    span = 1,
    full = false,
    accent = false,
    stretch = false,
    center = false,
    beside,
    aside,
    foot,
    children,
  }: {
    title?: string;
    span?: number;
    full?: boolean;
    accent?: boolean;
    /** The body fills the panel's height (screens with a fixed grid). */
    stretch?: boolean;
    /** The body's content sits in the middle of the free height. */
    center?: boolean;
    /** Shown next to the title: a value that has no place of its own right now. */
    beside?: Snippet;
    /** Shown right of the title: a mode, a count, a time. */
    aside?: Snippet;
    /** Details at the bottom, under a rule (heart rate under the vitals, the balance …). */
    foot?: Snippet;
    children: Snippet;
  } = $props();
</script>

<section class={['panel', { accent, full, stretch, wide: span > 1 }]} style:--span={span}>
  {#if title || aside}
    <header>
      {#if title}<h2>{title}</h2>{/if}
      {#if beside}<div class="beside">{@render beside()}</div>{/if}
      {#if aside}<div class="aside">{@render aside()}</div>{/if}
    </header>
  {/if}
  <div class={['body', { center }]}>{@render children()}</div>
  {#if foot}<footer>{@render foot()}</footer>{/if}
</section>

<style>
  .panel {
    grid-column: span min(var(--span), var(--span-max, 4));
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    padding: var(--pad);
    overflow: hidden;
  }
  .full { grid-column: 1 / -1; }
  /* A panel never spans more columns than fit (one column is 21em wide, see app.css). */
  @container (max-width: 43em) {
    .wide { grid-column: 1 / -1; }
  }
  @container (max-width: 64em) {
    .panel { --span-max: 2; }
  }
  :global([data-layout='bar']) .panel {
    grid-column: auto;
    flex: var(--span) 1 0;
  }
  /* Outside the bar, a panel is as tall as its content. */
  :global([data-layout='bar']) .body { flex: 1; }
  :global([data-layout]:not([data-layout='bar'])) .body { flex: none; }
  :global([data-layout]) .panel.stretch .body { flex: 1; }
  .accent {
    border-color: color-mix(in srgb, var(--accent) 75%, var(--line));
    box-shadow: 0 0 calc(var(--u) * 3) color-mix(in srgb, var(--accent) 10%, transparent) inset;
  }
  :global([data-tall='true']) .accent { box-shadow: none; }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--u);
    margin: 0 0 calc(var(--u) * 1.5);
    min-width: 0;
  }
  h2 {
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--fs-m);
    font-weight: 600;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  /* It comes and goes, so it adds no height. */
  .beside { flex: none; margin: calc(var(--u) * -1) auto calc(var(--u) * -1) 0; }
  .aside {
    display: flex;
    align-items: center;
    gap: var(--u);
    flex: none;
    font-size: var(--fs-s);
    color: var(--muted);
  }
  .body {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: var(--u);
  }
  .body.center { justify-content: center; }
  footer {
    flex: none;
    margin-top: var(--u);
    padding-top: calc(var(--u) * 1.5);
    border-top: 1px solid var(--line);
    min-width: 0;
  }
  :global([data-tablet='true']) .accent { border-color: var(--line); box-shadow: none; }
  :global([data-tablet='true']) h2 { font-size: var(--fs-s); letter-spacing: 0.04em; }
  /* High bars: buttons and signs beside the title add no height, so that the titles of all panels
     stand in one line. */
  :global([data-tall='true']) .aside { position: relative; z-index: 1; margin-block: calc(var(--hit) * -0.5); }
  /* Buttons there keep off the panel's edge, lamps off the values below. */
  :global([data-tall='true']) .aside:has(:global(.tile)) { top: calc(var(--u) * 0.8); }
  :global([data-tall='true']) .aside :global(.flags.flags) { grid-auto-rows: calc(var(--fs) * 1.7); }
</style>
