<script lang="ts">
  // Settings: which emotes are favourites. Every button keeps its place; a tick marks the chosen ones.
  import Panel from './Panel.svelte';
  import { MAX_FAVOURITES } from '../lib/actionlists';
  import { emotes } from '../lib/emotes.svelte';
  import { t } from '../lib/i18n/index.svelte';
  import type { MessageKey } from '../lib/i18n/en';

  let { onerror }: { onerror: (message: string | null) => void } = $props();

  async function save(change: Promise<void>) {
    onerror(null);
    try {
      await change;
    } catch (e) {
      onerror((e as Error).message);
    }
  }
</script>

<Panel title={t('settings.emotes.title')}>
  {#snippet aside()}<span class={['count', { full: emotes.full }]}>{t('settings.emotes.count', { n: emotes.favourites.length, max: MAX_FAVOURITES })}</span>{/snippet}
  <p>{t('settings.emotes.what', { max: MAX_FAVOURITES })}</p>
  <div class="grid">
    {#each emotes.all as e (e)}
      {const on = $derived(emotes.favourites.includes(e))}
      <button type="button" class={{ on }} aria-pressed={on} disabled={!on && emotes.full} onclick={() => save(emotes.toggle(e))}>
        {#if on}<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>{/if}
        <span>{t(`emote.${e}` as MessageKey)}</span>
      </button>
    {/each}
  </div>
  <div class="foot">
    <button type="button" disabled={emotes.isDefault} onclick={() => save(emotes.reset())}>{t('settings.emotes.reset')}</button>
    {#if emotes.full}<span class="hint">{t('settings.emotes.full')}</span>{/if}
  </div>
</Panel>

<style>
  p { margin: 0; font-size: var(--fs-m); line-height: 1.45; }
  .count { font-family: var(--font-display); font-size: var(--fs-s); font-weight: 600; letter-spacing: 0.04em; white-space: nowrap; color: var(--muted); }
  .count.full { color: var(--info); }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(max(calc(var(--fs) * 7.5), 13%), 1fr)); gap: var(--u); }
  button {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    min-width: 0;
    min-height: var(--hit);
    padding: calc(var(--u) * 0.4) 1.7em;
    font-family: var(--font-display);
    font-size: var(--fs-m);
    font-weight: 600;
    line-height: 1.1;
    letter-spacing: 0.04em;
    text-align: center;
    text-transform: uppercase;
    color: var(--text);
    background: var(--panel);
    border: 1px solid color-mix(in srgb, var(--muted) 45%, var(--panel));
    border-radius: calc(var(--radius) * 0.6);
    cursor: pointer;
    touch-action: manipulation;
  }
  button span { min-width: 0; hyphens: auto; overflow-wrap: anywhere; }
  /* The look of the favourites on the on-foot screens (ActionButton.svelte). */
  .on { color: #bae6fd; border-color: color-mix(in srgb, var(--info) 60%, var(--panel)); background: color-mix(in srgb, var(--info) 10%, var(--panel)); }
  button:disabled { opacity: 0.5; cursor: default; }
  svg { position: absolute; left: 0.4em; width: 1.15em; height: 1.15em; fill: none; stroke: var(--info); stroke-width: 3; stroke-linecap: round; stroke-linejoin: round; }
  .foot { display: flex; flex-wrap: wrap; align-items: center; gap: calc(var(--u) * 1.6); }
  .hint { flex: 1; min-width: 12em; font-size: var(--fs-s); font-weight: 500; line-height: 1.45; color: var(--muted); }
  :global([data-phone='true']) .grid { grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; }
  :global([data-hand='true']) .grid button { min-height: 52px; padding: 4px; font-size: 15px; letter-spacing: 0; }
  /* The tick in the corner leaves narrow buttons their width. */
  :global([data-hand='true']) .grid svg { top: 2px; left: 3px; width: 15px; height: 15px; }
</style>
