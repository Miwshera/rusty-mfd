<script lang="ts">
  // One calm line when the game refused an action (a menu is open, pressed too fast, ...).
  // Disappears by itself; never a dialog.
  import { fade } from 'svelte/transition';
  import { actions } from '../lib/actions.svelte';
  import { has, t } from '../lib/i18n/index.svelte';
</script>

{#if actions.hint}
  <div class="hint" role="status" transition:fade={{ duration: 150 }}>
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M5.6 5.6l12.8 12.8" /></svg>
    {has(actions.hint.key) ? t(actions.hint.key, actions.hint.params) : actions.hint.key}
  </div>
{/if}

<style>
  .hint {
    position: absolute;
    left: 50%;
    bottom: var(--gap);
    transform: translateX(-50%);
    z-index: 10;
    display: flex;
    align-items: center;
    gap: 0.6em;
    max-width: calc(100% - var(--gap) * 2);
    padding: calc(var(--u) * 0.9) calc(var(--u) * 2);
    font-size: var(--fs-m);
    color: #fecaca;
    background: color-mix(in srgb, var(--crit) 18%, #05070a 90%);
    border: 1px solid color-mix(in srgb, var(--crit) 60%, transparent);
    border-radius: var(--radius);
    box-shadow: 0 0 calc(var(--u) * 3) rgb(0 0 0 / 0.6);
    pointer-events: none;
  }
  svg { width: 1.2em; flex: none; fill: none; stroke: var(--crit); stroke-width: 2; stroke-linecap: round; }
  :global([data-phone='true']) .hint { width: calc(100% - 24px); }
</style>
