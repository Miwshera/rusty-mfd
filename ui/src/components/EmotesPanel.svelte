<script lang="ts">
  // Emotes: the favourites in a row of their own, then the rest. Fewer than a row of them lead the
  // rest in one grid, so that the number of rows stays the same. `perPage`: on short screens the rest come in pages.
  import Panel from './Panel.svelte';
  import ActionButton from './ActionButton.svelte';
  import { actions } from '../lib/actions.svelte';
  import { MAX_FAVOURITES } from '../lib/actionlists';
  import { emotes } from '../lib/emotes.svelte';
  import { t } from '../lib/i18n/index.svelte';
  import type { MessageKey } from '../lib/i18n/en';

  let { perPage = 0, columns = 7 }: { perPage?: number; columns?: number } = $props();

  const has = (e: string) => actions.has(`emote_${e}`);
  const offered = $derived(emotes.favourites.filter(has));
  const favourites = $derived(offered.length === MAX_FAVOURITES ? offered : []);
  const rest = $derived([...(favourites.length ? [] : offered), ...emotes.rest.filter(has)]);
  const pages = $derived(perPage > 0 ? Math.max(1, Math.ceil(rest.length / perPage)) : 1);
  let page = $state(0);
  const shown = $derived(perPage > 0 ? rest.slice(page * perPage, (page + 1) * perPage) : rest);
  $effect(() => {
    if (page >= pages) page = 0;
  });
</script>

{#snippet aside()}
  {#if pages > 1}
    <div class="pages">
      {#each { length: pages } as _, i (i)}
        <button type="button" class={{ current: page === i }} onclick={() => (page = i)}>{t('emotes.page', { n: i + 1, total: pages })}</button>
      {/each}
    </div>
  {:else}
    <span class="count">{favourites.length + rest.length}</span>
  {/if}
{/snippet}

<Panel title={t('panel.emotes')} stretch {aside}>
  <div class="emotes" style:--cols={columns} style:--favs={Math.max(1, favourites.length)} style:--rows={Math.max(1, Math.ceil(shown.length / columns))}>
    {#if favourites.length}
      <div class="favs">
        {#each favourites as e (e)}
          <ActionButton name="emote_{e}" label={t(`emote.${e}` as MessageKey)} favourite />
        {/each}
      </div>
    {/if}
    <div class="rest">
      {#each shown as e (e)}
        <ActionButton name="emote_{e}" label={t(`emote.${e}` as MessageKey)} favourite={offered.includes(e)} />
      {/each}
    </div>
  </div>
</Panel>

<style>
  .emotes { flex: 1; min-height: 0; display: flex; flex-direction: column; gap: var(--u); }
  /* The bar has no room to scroll: with a contract below, the rows give way a little. */
  :global([data-layout='bar']) .emotes { --row: calc(var(--hit) * 0.88); }
  :global([data-layout='bar']) .emotes > div { --hit: var(--row); }
  .favs {
    flex: 1 1 0;
    min-height: var(--hit);
    display: grid;
    grid-auto-rows: 1fr;
    grid-template-columns: repeat(auto-fit, minmax(max(calc(var(--fs) * 6.5), calc((100% - (var(--favs) - 1) * var(--u)) / var(--favs))), 1fr));
    gap: var(--u);
  }
  .rest {
    display: grid;
    grid-template-columns: repeat(
      auto-fit,
      minmax(max(calc(var(--fs) * 6.5), calc((100% - (var(--cols) - 1) * var(--u)) / var(--cols))), 1fr)
    );
    /* As many shares of the height as rows, so every row matches the favourites' row. */
    flex: var(--rows) 1 0;
    min-height: calc(var(--rows) * var(--hit) + (var(--rows) - 1) * var(--u));
    grid-auto-rows: 1fr;
    gap: var(--u);
  }
  .count { font-size: var(--fs-s); color: var(--muted); }
  .pages { display: flex; gap: calc(var(--u) * 0.6); }
  .pages button {
    min-height: calc(var(--hit) * 0.8);
    padding: 0 calc(var(--u) * 1.2);
    font-family: var(--font-display);
    font-size: var(--fs-s);
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--muted);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.6);
    cursor: pointer;
  }
  .pages .current { color: var(--accent-text); border-color: var(--accent); }
  :global([data-tablet='true']) .rest { grid-template-columns: repeat(var(--cols), minmax(0, 1fr)); }
  :global([data-tablet='true']) .favs { grid-template-columns: repeat(var(--favs), minmax(0, 1fr)); }
  :global([data-tablet='true']) .emotes, :global([data-tablet='true']) .favs, :global([data-tablet='true']) .rest { gap: calc(var(--px) * 7); }
</style>
