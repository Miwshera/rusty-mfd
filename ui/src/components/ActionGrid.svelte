<script lang="ts" module>
  export interface ActionItem {
    name: string;
    label: string;
    icon?: string;
    active?: boolean;
  }
</script>

<script lang="ts">
  // The actions of a list that the game offers now, as a grid of buttons. Nothing when none is
  // available (actions off, or the game lists none of them).
  import ActionButton from './ActionButton.svelte';
  import { actions } from '../lib/actions.svelte';

  let { items, columns = 4 }: { items: ActionItem[]; columns?: number } = $props();

  const shown = $derived(items.filter((i) => actions.has(i.name)));
</script>

{#if shown.length}
  <div class="grid" style:--cols={columns}>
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
      minmax(max(calc(var(--fs) * 8.5), calc((100% - (var(--cols) - 1) * var(--u)) / var(--cols))), 1fr)
    );
    gap: var(--u);
  }
</style>
