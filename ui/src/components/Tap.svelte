<script lang="ts">
  // Makes a value or tag a switch for a game action while actions are on (master mode, seat
  // mode, quantum drive, G meter): the same look, plus the switch bar and the press states.
  // Without the action it renders its content unchanged.
  import type { Snippet } from 'svelte';
  import { actions } from '../lib/actions.svelte';
  import { press } from '../lib/press';

  let {
    name,
    watch,
    children,
    block = false,
    tile = false,
  }: {
    name: string;
    watch?: () => unknown;
    children: Snippet;
    block?: boolean;
    /** A tile of touch size, like the switches in the panels; without the action it only shows. */
    tile?: boolean;
  } = $props();
</script>

{#if actions.has(name)}
  <button
    type="button"
    class={['tap', actions.states[name], { block, tile }]}
    {@attach press({ onpress: () => actions.trigger(name, { watch }) })}
  >
    {@render children()}
  </button>
{:else if tile}
  <div class="tile show">{@render children()}</div>
{:else}
  {@render children()}
{/if}

<style>
  .tap {
    position: relative;
    display: inline-flex;
    align-items: center;
    padding: 0 0 calc(var(--u) * 0.9);
    margin: 0;
    font: inherit;
    color: inherit;
    text-align: inherit;
    background: none;
    border: 0;
    border-radius: calc(var(--radius) * 0.6);
    cursor: pointer;
    touch-action: manipulation;
    user-select: none;
    -webkit-user-select: none;
  }
  .block { display: flex; flex-direction: column; align-items: stretch; width: 100%; }
  /* On high bars the bar of a box sits inside its edge. */
  :global(:is([data-tall='true'], [data-tablet='true'])) .block { padding-bottom: 0; }
  .tap::after {
    content: '';
    position: absolute;
    left: 50%;
    bottom: 2px;
    width: min(1.6em, 40%);
    height: 3px;
    border-radius: 2px;
    transform: translateX(-50%);
    background: var(--accent);
  }
  .tile {
    display: flex;
    align-items: center;
    min-height: var(--hit);
    padding: 0 calc(var(--u) * 2);
    font-family: var(--font-display);
    font-size: var(--fs-m);
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    white-space: nowrap;
    color: var(--accent-text);
    background: var(--raised);
    border: 1px solid color-mix(in srgb, var(--accent) 55%, var(--panel));
    border-radius: calc(var(--radius) * 0.6);
  }
  .tile::after, :global(:is([data-tall='true'], [data-tablet='true'])) .block::after { bottom: 6px; }
  .show { color: var(--text); border-color: var(--line); }
  .tap:global([data-pressed]) { outline: 2px solid var(--accent-text); outline-offset: 2px; }
  .waiting { outline: 1px solid var(--info); outline-offset: 2px; }
  .waiting::after { background: var(--info); }
  .refused { outline: 2px solid var(--crit); outline-offset: 2px; }
  .refused::after { background: var(--crit); }
</style>
