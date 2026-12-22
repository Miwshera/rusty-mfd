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
  }: { name: string; watch?: () => unknown; children: Snippet; block?: boolean } = $props();
</script>

{#if actions.has(name)}
  <button
    type="button"
    class={['tap', actions.states[name], { block }]}
    {@attach press({ onpress: () => actions.trigger(name, { watch }) })}
  >
    {@render children()}
  </button>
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
  .tap:global([data-pressed]) { outline: 2px solid var(--accent-text); outline-offset: 2px; }
  .waiting { outline: 1px solid var(--info); outline-offset: 2px; }
  .waiting::after { background: var(--info); }
  .refused { outline: 2px solid var(--crit); outline-offset: 2px; }
  .refused::after { background: var(--crit); }
</style>
