<script lang="ts">
  // The panels of a tablet screen in their places (tree.ts). The user may swap them
  // (lib/layout.svelte.ts); a panel brings its height along.
  import type { Snippet } from 'svelte';
  import { untrack } from 'svelte';
  import Alerts from '../../components/Alerts.svelte';
  import { Arranger, layout, type ArrangeableScreen } from '../../lib/layout.svelte';
  import { telemetry } from '../../lib/telemetry.svelte';
  import { prune, sizeOf, type Node, type Size } from './tree';

  let {
    screen,
    designed,
    tree,
    sizes,
    panel,
  }: {
    screen: ArrangeableScreen;
    /** The panels that show now; the places in `tree` carry the same names. */
    designed: string[];
    tree: Node;
    sizes: Record<string, Size | undefined>;
    panel: Snippet<[string]>;
  } = $props();

  const order = $derived(layout.order(screen, designed));
  const arr = new Arranger(untrack(() => screen), () => order);
  const root = $derived(prune(tree, (id) => designed.includes(id)));
  const shownIn = (slot: string) => order[designed.indexOf(slot)];
  const size = (node: Node) => sizeOf(node, (slot) => sizes[shownIn(slot)] ?? [1, 100]);
  const alert = $derived(telemetry.link === 'open' && (telemetry.snap?.alerts?.length ?? 0) > 0);
</script>

{#snippet place(node: Node, inRow: boolean, loose: boolean)}
  {const [grow, min] = $derived(size(node))}
  {const style = $derived(
    inRow
      ? `flex: ${typeof node === 'string' ? 1 : (node.w ?? 1)} 1 0`
      : `flex: ${grow} ${loose ? 1 : 0} calc(var(--px) * ${min}); min-height: ${loose ? 0 : `calc(var(--px) * ${min})`}`,
  )}
  {#if typeof node === 'string'}
    {const i = $derived(designed.indexOf(node))}
    <div
      class={['slot', { picked: arr.from === i, over: arr.from !== null && arr.over === i && arr.over !== arr.from }]}
      data-slot={i}
      role="group"
      {style}
      onpointerdown={(e) => arr.down(e, i)}
    >
      {@render panel(shownIn(node))}
    </div>
  {:else}
    <div class={node.dir} {style}>
      {#if node.alert}<div class="strip"><Alerts /></div>{/if}
      {#each node.items as n, i (i)}{@render place(n, node.dir === 'row', loose || (!!node.alert && alert))}{/each}
    </div>
  {/if}
{/snippet}

<div class="tablet">
  {#if root}
    <div class="fit" style:min-height="calc(var(--px) * {size(root)[1]})">{@render place(root, true, false)}</div>
  {/if}
</div>

<style>
  .tablet { height: 100%; overflow: hidden auto; scrollbar-width: none; font-size: var(--fs); }
  .fit { height: 100%; display: flex; }
  .row, .col { display: flex; gap: var(--gap); min-width: 0; }
  .col { flex-direction: column; }
  /* The panels look at the size of their place. */
  .slot { container: slot / size; display: flex; flex-direction: column; min-width: 0; }
  .slot > :global(.panel) { flex: 1; }
  .strip { flex: none; container-type: inline-size; }
  .strip:not(:has(:global(.alert))) { display: none; }
</style>
