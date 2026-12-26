<script lang="ts">
  // "Connect phone or tablet": the QR code for other devices, and before that the permission for
  // them. The code gives access, so it shows only after a press and goes with the standby screen.
  import QrCode from './QrCode.svelte';
  import { api } from '../lib/api';
  import { nav } from '../lib/nav.svelte';
  import { standby } from '../lib/standby.svelte';
  import { t } from '../lib/i18n/index.svelte';

  let { open = $bindable(false) }: { open?: boolean } = $props();

  let dialog: HTMLDialogElement;
  $effect(() => {
    if (open && !dialog.open) {
      error = '';
      // The networks may have changed since the screen opened.
      void standby.loadInfo();
      dialog.showModal();
    } else if (!open && dialog.open) dialog.close();
  });

  const server = $derived(standby.info?.server);
  // The server sorts them: the home network comes first.
  const urls = $derived(server?.lan_urls ?? []);
  let chosen = $state('');
  const url = $derived(urls.find((u) => u === chosen) ?? urls[0]);

  let busy = $state(false);
  let error = $state('');
  async function allow() {
    if (!server || busy) return;
    busy = true;
    error = '';
    try {
      await api.putServer({ remote: true, port: server.port });
      await standby.loadInfo();
    } catch (e) {
      error = t('connect.failed', { message: (e as Error).message });
    } finally {
      busy = false;
    }
  }
</script>

<!-- A click on the backdrop (the dialog itself, outside the card) closes it; Escape too. -->
<dialog
  bind:this={dialog}
  aria-labelledby="connect-title"
  onclose={() => (open = false)}
  onclick={(e) => e.target === dialog && dialog.close()}
>
  <div class="card">
    <header>
      <h2 id="connect-title">{t('connect.title')}</h2>
      <button class="close" onclick={() => dialog.close()} aria-label={t('about.close')}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg>
      </button>
    </header>
    {#if !open || !server}
      <!-- Closed: no code in the page. -->
    {:else if url}
      <div class="body">
        <p class="scan">{t('connect.scan')}</p>
        <div class="code"><QrCode text={url} label={t('settings.devices.qr')} /></div>
        {#if urls.length > 1}
          <label>{t('connect.network')}
            <select value={url} onchange={(e) => (chosen = e.currentTarget.value)}>
              {#each urls as u (u)}<option value={u}>{new URL(u).host}</option>{/each}
            </select>
          </label>
        {/if}
        <p class="note">{t('connect.secret')}</p>
      </div>
    {:else if server.port_in_use !== undefined}
      <p>{t('settings.devices.port_in_use', { port: server.port_in_use, now: server.port })}</p>
      <button class="primary" onclick={() => nav.openSettings('devices')}>{t('offline.open_settings')}</button>
    {:else if !server.remote}
      <p>{t('connect.off')}</p>
      <p class="note">{t('settings.devices.firewall')}</p>
      <button class="primary" disabled={busy} onclick={allow}>{t('connect.allow')}</button>
    {:else}
      <p>{t('connect.no_network')}</p>
    {/if}
    {#if error}<p class="error" role="alert">{error}</p>{/if}
  </div>
</dialog>

<style>
  dialog {
    padding: 0;
    border: 0;
    background: transparent;
    width: calc(var(--fs) * 32);
    max-width: calc(100vw - 2 * var(--gap));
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
  .body { display: flex; flex-direction: column; gap: calc(var(--u) * 1.6); }
  .code { --qr: clamp(200px, 42vh, calc(var(--fs) * 24)); display: flex; justify-content: center; }
  p { margin: 0; font-size: var(--fs-m); line-height: 1.45; }
  .note { font-size: var(--fs-s); color: var(--muted); }
  .error { color: var(--danger); }
  label { display: flex; align-items: center; justify-content: center; gap: calc(var(--u) * 1.6); font-size: var(--fs-m); color: var(--muted); }
  select, button {
    min-height: max(var(--hit), calc(var(--fs) * 2.6));
    background: var(--track);
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.5);
    color: var(--text);
    cursor: pointer;
  }
  select { min-width: 0; padding: 0 calc(var(--u) * 1.6); }
  .close { flex: none; display: flex; align-items: center; justify-content: center; width: max(var(--hit), calc(var(--fs) * 2.6)); }
  .primary {
    padding: 0 calc(var(--u) * 3);
    font-family: var(--font-display);
    font-size: calc(var(--fs) * 1.1);
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--bg);
    background: var(--accent);
    border-color: var(--accent);
  }
  .primary:disabled { opacity: 0.65; cursor: default; }
  svg { width: calc(var(--fs) * 1.3); height: calc(var(--fs) * 1.3); fill: none; stroke: currentColor; stroke-width: 2.2; stroke-linecap: round; }
  /* Flat displays and phones on their side: the code beside the texts. */
  @media (min-aspect-ratio: 2/1), (max-height: 560px) and (min-width: 560px) {
    dialog { width: calc(var(--fs) * 46); }
    .body { display: grid; grid-template-columns: auto minmax(0, 1fr); align-content: center; column-gap: calc(var(--u) * 3); }
    .code { grid-area: 1 / 1 / span 3; align-self: center; }
    .body > :not(.code) { grid-column: 2; }
    .scan { align-self: end; }
    label { justify-content: flex-start; }
  }
</style>
