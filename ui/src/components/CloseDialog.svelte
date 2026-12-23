<script lang="ts">
  // The first time the app window is closed: quit, or keep running in the system tray? The
  // answer is remembered (Setup › Display profile changes it). The app asks with an event.
  import { api } from '../lib/api';
  import { t } from '../lib/i18n/index.svelte';

  let dialog: HTMLDialogElement;
  let error = $state('');

  function ask() {
    error = '';
    // Tells the app that the question is on screen; without that, the next click on X quits.
    api.windowAction({ action: 'asked' }).catch(() => {});
    if (!dialog.open) dialog.showModal();
  }

  async function choose(on_close: 'tray' | 'quit') {
    try {
      await api.windowTray({ on_close });
      await api.windowAction({ action: on_close === 'tray' ? 'hide' : 'quit' });
      dialog.close();
    } catch (e) {
      error = (e as Error).message;
    }
  }

  $effect(() => {
    window.addEventListener('rusty-mfd:close', ask);
    return () => window.removeEventListener('rusty-mfd:close', ask);
  });
</script>

<!-- Escape or a click on the backdrop: the window stays open and asks again next time. -->
<dialog bind:this={dialog} aria-labelledby="close-title" onclick={(e) => e.target === dialog && dialog.close()}>
  <div class="card">
    <h2 id="close-title">{t('close.title')}</h2>
    <p>{t('close.text')}</p>
    <div class="row">
      <button class="primary" onclick={() => choose('tray')}>{t('close.tray')}</button>
      <button onclick={() => choose('quit')}>{t('close.quit')}</button>
      <button class="plain" onclick={() => dialog.close()}>{t('close.cancel')}</button>
    </div>
    {#if error}<p class="error">{error}</p>{/if}
    <p class="note">{t('close.note')}</p>
  </div>
</dialog>

<style>
  dialog {
    padding: 0;
    border: 0;
    background: transparent;
    max-width: min(calc(var(--fs) * 38), calc(100vw - 2 * var(--gap)));
    max-height: calc(100vh - 2 * var(--gap));
    color: var(--text);
  }
  dialog::backdrop { background: rgb(5 8 12 / 0.8); }
  .card {
    display: flex;
    flex-direction: column;
    gap: calc(var(--u) * 2);
    padding: calc(var(--u) * 3);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    box-shadow: 0 12px 40px rgb(0 0 0 / 0.6);
  }
  h2 { margin: 0; font-family: var(--font-display); font-size: var(--fs-l); font-weight: 700; letter-spacing: 0.04em; }
  p { margin: 0; font-size: var(--fs-m); line-height: 1.45; }
  .row { display: flex; flex-wrap: wrap; gap: calc(var(--u) * 1.4); }
  button {
    min-height: max(var(--hit), calc(var(--fs) * 2.6));
    padding: 0 calc(var(--u) * 2.6);
    font-family: var(--font-display);
    font-size: var(--fs-m);
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--text);
    background: var(--track);
    border: 1px solid color-mix(in srgb, var(--muted) 35%, var(--line));
    border-radius: calc(var(--radius) * 0.5);
    cursor: pointer;
  }
  .primary { background: var(--accent); border-color: var(--accent); color: var(--bg); }
  .plain { background: none; border-color: transparent; color: var(--muted); }
  .note { font-size: var(--fs-s); color: var(--muted); }
  .error { color: var(--danger); }
</style>
