<script lang="ts">
  // "About RustyMFD": licence, independence, privacy, trademarks. Opened from the rail.
  import { t } from '../lib/i18n/index.svelte';

  let { open = $bindable(false), version = '' }: { open?: boolean; version?: string } = $props();

  let dialog: HTMLDialogElement;
  $effect(() => {
    if (open && !dialog.open) dialog.showModal();
    else if (!open && dialog.open) dialog.close();
  });
</script>

<!-- A click on the backdrop (the dialog itself, outside the card) closes it; Escape too. -->
<dialog
  bind:this={dialog}
  aria-labelledby="about-title"
  onclose={() => (open = false)}
  onclick={(e) => e.target === dialog && dialog.close()}
>
  <div class="card">
    <header>
      <h2 id="about-title">{t('about.open')}</h2>
      <button onclick={() => dialog.close()} aria-label={t('about.close')}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg>
      </button>
    </header>
    <p><strong>RustyMFD {version}</strong> · {t('settings.about.license')}</p>
    <p>{t('settings.about.independent')}</p>
    <p class="note">{t('settings.about.privacy')}</p>
    <p class="credit">{t('settings.about.sounds')}</p>
    <p class="note fine">{t('settings.about.trademarks')}</p>
  </div>
</dialog>

<style>
  dialog {
    padding: 0;
    border: 0;
    background: transparent;
    max-width: min(calc(var(--fs) * 36), calc(100vw - 2 * var(--gap)));
    max-height: calc(100vh - 2 * var(--gap));
    color: var(--text);
  }
  dialog::backdrop { background: rgb(5 8 12 / 0.8); }
  .card {
    display: flex;
    flex-direction: column;
    gap: calc(var(--u) * 1.6);
    padding: calc(var(--u) * 2.4);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    box-shadow: 0 12px 40px rgb(0 0 0 / 0.6);
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--u);
    padding-bottom: calc(var(--u) * 1.6);
    border-bottom: 1px solid var(--line);
  }
  h2 { margin: 0; font-family: var(--font-display); font-size: var(--fs-m); font-weight: 700; letter-spacing: 0.08em; text-transform: uppercase; }
  button {
    display: flex;
    align-items: center;
    justify-content: center;
    width: var(--hit);
    height: var(--hit);
    background: var(--track);
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.5);
    color: var(--text);
    cursor: pointer;
  }
  button { min-width: calc(var(--fs) * 2.6); min-height: calc(var(--fs) * 2.6); }
  svg { width: calc(var(--fs) * 1.3); height: calc(var(--fs) * 1.3); fill: none; stroke: currentColor; stroke-width: 2.2; stroke-linecap: round; }
  p { margin: 0; font-size: var(--fs-m); line-height: 1.45; }
  .credit { font-size: var(--fs-s); }
  .note { font-size: var(--fs-s); color: var(--info); }
  .fine { padding-top: calc(var(--u) * 1.6); border-top: 1px solid var(--line); color: var(--muted); }
</style>
