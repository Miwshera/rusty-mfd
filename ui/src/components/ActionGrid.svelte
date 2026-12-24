<script lang="ts" module>
  export interface ActionItem {
    name: string;
    label: string;
    icon?: string;
    active?: boolean;
    /** Shows its state with a switch bar. */
    toggle?: boolean;
  }
</script>

<script lang="ts">
  // The actions of a list that the game offers now, as a grid of buttons. Nothing when none is
  // available (actions off, or the game lists none of them).
  import ActionButton from './ActionButton.svelte';
  import { actions } from '../lib/actions.svelte';

  // `large`: few buttons in a large panel.
  // `min`: the narrowest a button may get, in em.
  let { items, columns = 4, large = false, min = 8.5 }: { items: ActionItem[]; columns?: number; large?: boolean; min?: number } = $props();

  const shown = $derived(items.filter((i) => actions.has(i.name)));
</script>

{#if shown.length}
  <div class={['grid', { large }]} style:--cols={columns} style:--min={min}>
    {#each shown as item (item.name)}
      <ActionButton {...item} />
    {/each}
  </div>
{/if}

<style>
  .grid {
    display: grid;
    /* At most --cols columns; fewer where a button would get narrower than its label needs. */
    grid-template-columns: repeat(
      auto-fit,
      minmax(max(calc(var(--fs) * var(--min)), calc((100% - (var(--cols) - 1) * var(--u)) / var(--cols))), 1fr)
    );
    gap: var(--u);
  }
  .large { grid-auto-rows: calc(var(--hit) * 1.7); }
</style>
