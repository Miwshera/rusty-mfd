<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    title,
    span = 1,
    full = false,
    accent = false,
    children,
  }: { title?: string; span?: number; full?: boolean; accent?: boolean; children: Snippet } = $props();
</script>

<section class={['panel', { accent, full, wide: span > 1 }]} style:--span={span}>
  {#if title}<h2>{title}</h2>{/if}
  <div class="body">{@render children()}</div>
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
  .accent {
    border-color: color-mix(in srgb, var(--accent) 55%, var(--line));
    box-shadow: 0 0 calc(var(--u) * 3) color-mix(in srgb, var(--accent) 12%, transparent) inset;
  }
  h2 {
    margin: 0 0 calc(var(--u) * 1.5);
    font-size: var(--fs-s);
    font-weight: 600;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: var(--muted);
  }
  .body {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: var(--u);
  }
</style>
