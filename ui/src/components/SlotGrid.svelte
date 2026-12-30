<script module lang="ts">
  /**
   * A slot's size per layout: `wide` columns of 12 (and `rows`) on monitors, `portrait` columns
   * of 2 on tablets, `bar` its share of the strip's width. Small screens (`standard`) let the
   * panels flow as before.
   */
  export interface Slot {
    wide: number;
    rows?: number;
    portrait?: 1 | 2;
    bar: number;
  }

  /** High bars: a fixed grid of `columns` and twelve rows; each slot's place as a grid area. */
  export interface Tall {
    columns: string;
    areas: string[];
  }
</script>

<script lang="ts">
  // The panels of a game screen in slots that fill the screen. The slots keep their size and
  // place; the user's arrangement (lib/layout.svelte.ts) only says which panel sits in which.
  import type { Snippet } from 'svelte';
  import { untrack } from 'svelte';
  import { display } from '../lib/profile.svelte';
  import { Arranger, layout, type ArrangeableScreen } from '../lib/layout.svelte';

  let {
    screen,
    designed,
    slots,
    panel,
    tall,
  }: {
    screen: ArrangeableScreen;
    /** Panel ids in their designed order: the slots' default content. */
    designed: string[];
    /** One per designed panel, in slot order. */
    slots: Slot[];
    panel: Snippet<[string]>;
    /** Used on high bars instead of the shares of the width. */
    tall?: Tall;
  } = $props();

  const grid = $derived(display.tall ? tall : undefined);
  const order = $derived(layout.order(screen, designed));
  const arr = new Arranger(untrack(() => screen), () => order);
</script>

<div class={['slots', { tall: grid }]} style:--columns={grid?.columns}>
  {#each order as id, i (id)}
    {const s = $derived(slots[i] ?? slots[slots.length - 1])}
    <div
      class={['slot', { picked: arr.from === i, over: arr.from !== null && arr.over === i && arr.over !== arr.from }]}
      data-slot={i}
      role="group"
      style:--w={s.wide}
      style:--rows={s.rows ?? 1}
      style:--p={s.portrait ?? 2}
      style:--b={s.bar}
      style:grid-area={grid?.areas[i]}
      onpointerdown={(e) => arr.down(e, i)}
    >
      {@render panel(id)}
    </div>
  {/each}
</div>

<style>
  .slots {
    height: 100%;
    min-height: 0;
    display: grid;
    gap: var(--gap);
    font-size: var(--fs);
    overflow-y: auto;
    container-type: inline-size;
  }
  .slot { display: flex; flex-direction: column; gap: var(--gap); min-width: 0; min-height: 0; }
  .slot > :global(.panel) { flex: 1; }

  /* Monitors: twelve columns, rows sharing the height. */
  :global([data-layout='wide']) .slots {
    grid-template-columns: repeat(12, minmax(0, 1fr));
    grid-auto-rows: minmax(min-content, 1fr);
    grid-auto-flow: row dense;
  }
  :global([data-layout='wide']) .slot { grid-column: span var(--w); grid-row: span var(--rows); }

  /* Tablets: two columns, rows sharing the height. */
  :global([data-layout='portrait']) .slots {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    grid-auto-rows: minmax(min-content, 1fr);
    grid-auto-flow: row dense;
  }
  :global([data-layout='portrait']) .slot { grid-column: span var(--p); }

  /* The bar: one row, each slot its share of the width. */
  :global([data-layout='bar']) .slots { display: flex; flex-direction: row; overflow: hidden; }
  :global([data-layout='bar']) .slot { flex: var(--b) 1 0; }

  :global([data-layout='bar']) .slots.tall {
    display: grid;
    grid-template-columns: var(--columns);
    grid-template-rows: repeat(12, minmax(0, 1fr));
  }
  /* Each place has a fixed size there, so the panels can adapt to a low one. */
  :global([data-layout='bar']) .tall > .slot { container: slot / size; }

  /* Small screens: the panels flow in as many columns as fit, as tall as their content. */
  :global([data-layout='standard']) .slots {
    grid-template-columns: repeat(auto-fit, minmax(min(calc(var(--fs) * 21), 100%), 1fr));
    grid-auto-rows: min-content;
    grid-auto-flow: row dense;
    align-content: start;
  }
  :global([data-layout='standard']) .slot { grid-column: span min(var(--p), 2); }
  @container (max-width: 43em) {
    :global([data-layout='standard']) .slot { grid-column: 1 / -1; }
  }
</style>
