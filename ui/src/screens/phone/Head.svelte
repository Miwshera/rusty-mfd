<script lang="ts">
  // The top line of Setup and the data page: a title, on inner pages with the way back.
  import type { Snippet } from 'svelte';
  import { t } from '../../lib/i18n/index.svelte';

  let { title, onback, children }: { title: string; onback?: () => void; children?: Snippet } = $props();
</script>

<header>
  {#if onback}
    <button onclick={onback} aria-label={t('phone.back')}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 5l-7 7 7 7" /></svg><span>{title}</span></button>
  {:else}<h1>{title}</h1>{/if}
  {@render children?.()}
</header>

<style>
  header { flex: none; min-height: 52px; margin: -8px -12px 0; padding: 0 12px; display: flex; align-items: center; justify-content: space-between; gap: 12px; background: var(--panel); border-bottom: 1px solid var(--line); }
  h1 { margin: 0; font-family: var(--font-display); font-size: 16px; font-weight: 600; letter-spacing: 0.04em; text-transform: uppercase; }
  button { min-height: 52px; min-width: 0; margin-left: -12px; padding: 0 12px; display: flex; align-items: center; gap: 8px; font-family: var(--font-body); font-size: 18px; font-weight: 600; color: var(--text); background: none; border: 0; cursor: pointer; }
  span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  svg { flex: none; width: 22px; height: 22px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  :global([data-wide='true']) header { margin: 0; border: 1px solid var(--line); border-radius: 10px; }
  :global([data-tablet='true']) header { margin: 0; border: 1px solid var(--line); border-radius: 8px; }
</style>
