<script lang="ts">
  // A new version of rusty-mfd: a quiet strip at the bottom of every screen. Nothing installs
  // unless the user presses the button, and only on the computer that runs rusty-mfd.
  import { updates } from '../lib/update.svelte';
  import { t } from '../lib/i18n/index.svelte';

  updates.start();

  const s = $derived(updates.status);
  const version = $derived(updates.offer);
  const kind = $derived(s?.state.kind);
  const percent = $derived(s?.state.kind === 'downloading' ? s.state.percent : null);
  const message = $derived(
    s?.state.kind === 'error' ? s.state.message : updates.tried ? updates.requestError : null,
  );
</script>

{#if s && version}
  <div class={['update', { error: message }]} role="status">
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3v12M7 10l5 5 5-5M4 20h16" /></svg>
    <div class="text">
      {#if kind === 'downloading'}
        <strong>{percent === null ? t('update.downloading', { version }) : t('update.downloading.pct', { version, pct: percent })}</strong>
        {#if percent !== null}<span class="bar"><span style:width="{percent}%"></span></span>{/if}
      {:else if kind === 'installing'}
        <strong>{t('update.installing', { version })}</strong>
      {:else}
        <strong>{t('update.available', { version })}</strong>
        {#if message}
          <span>{t('update.failed', { message })}</span>
        {:else if s.install === 'unmanaged'}
          <span>{t('update.manual')}</span>
        {:else if !s.can_install}
          <span>{t('update.remote')}</span>
        {:else}
          <span>{t('update.current', { version: s.current })}</span>
        {/if}
      {/if}
    </div>
    {#if kind !== 'downloading' && kind !== 'installing'}
      <div class="actions">
        <a class="button" href={s.release_url} target="_blank" rel="noopener noreferrer">
          {s.install === 'unmanaged' ? t('update.download') : t('update.notes')}
        </a>
        {#if s.can_install}
          <button class="primary" onclick={() => updates.install()}>{t('update.install')}</button>
        {/if}
        <button onclick={() => updates.later()}>{t('update.later')}</button>
      </div>
    {/if}
  </div>
{/if}

<style>
  .update {
    --c: var(--info);
    position: absolute;
    bottom: var(--gap);
    left: 50%;
    transform: translateX(-50%);
    z-index: 9;
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: calc(var(--u) * 1.5) calc(var(--u) * 2);
    width: min(calc(100% - var(--gap) * 2), calc(var(--fs) * 46));
    padding: calc(var(--u) * 1.2) calc(var(--u) * 2);
    border-radius: var(--radius);
    border: 1px solid color-mix(in srgb, var(--c) 60%, transparent);
    background: color-mix(in srgb, var(--c) 10%, #05070a 94%);
    box-shadow: 0 0 calc(var(--u) * 3) rgb(0 0 0 / 0.6);
  }
  .update.error { --c: var(--danger); }
  svg { width: calc(var(--fs) * 1.6); flex: none; fill: none; stroke: var(--c); stroke-width: 2; stroke-linejoin: round; stroke-linecap: round; }
  .text { flex: 1 1 calc(var(--fs) * 16); display: flex; flex-direction: column; gap: calc(var(--u) * 0.4); min-width: 0; }
  strong { font-size: var(--fs-m); color: var(--c); }
  span { font-size: var(--fs-s); color: var(--muted); }
  .bar { display: block; height: var(--u); border-radius: var(--u); background: var(--track); overflow: hidden; }
  .bar span { display: block; height: 100%; background: var(--c); transition: width 0.3s; }
  .actions { display: flex; gap: var(--u); flex-wrap: wrap; margin-left: auto; }
  button, .button {
    display: inline-flex;
    align-items: center;
    min-height: calc(var(--hit) * 0.85);
    padding: 0 calc(var(--u) * 2);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--track);
    color: var(--text);
    font-size: var(--fs-s);
    text-decoration: none;
    cursor: pointer;
  }
  .primary { background: var(--c); border-color: var(--c); color: var(--bg); font-weight: 700; }
  /* Above the navigation, over the page: its text needs the whole width. */
  :global([data-phone='true']) .update { width: calc(100% - 24px); }
  :global([data-phone='true']) .text { flex-basis: 60%; }
  :global([data-phone='true']) .actions { margin: 0; width: 100%; }
  :global([data-phone='true']) .actions > * { flex: 1; justify-content: center; min-height: 52px; }
</style>
