<script lang="ts">
  import Panel from '../components/Panel.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { nav } from '../lib/nav.svelte';
  import { t } from '../lib/i18n/index.svelte';

  const link = $derived(telemetry.link);
  const status = $derived(telemetry.snap?.status);

  const view = $derived.by(() => {
    if (link === 'unauthorized')
      return {
        title: t('offline.token.title'),
        text: t('offline.token.text'),
        settings: false,
      };
    if (link !== 'open') return { title: t('offline.link'), text: '', settings: false };
    switch (status?.state) {
      case 'auth_failed':
        return { title: t('offline.auth_failed'), text: status.error ?? '', settings: true };
      case 'connecting':
        return { title: t('offline.connecting.title'), text: t('offline.connecting.text'), settings: true };
      case 'connected':
        return { title: t('offline.connected.title'), text: t('offline.connected.text'), settings: false };
      default:
        return {
          title: t('offline.unreachable.title'),
          text: status?.error ?? t('offline.unreachable.text'),
          settings: true,
        };
    }
  });
</script>

<div class="panels">
  <Panel full>
    <div class="box">
      <div class="title">{view.title}</div>
      {#if view.text}<div class="text muted">{view.text}</div>{/if}
      {#if view.settings}
        <button onclick={() => nav.pin('settings')}>{t('offline.open_settings')}</button>
      {/if}
    </div>
  </Panel>
</div>

<style>
  .box { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; text-align: center; gap: calc(var(--u) * 2); }
  .title { font-size: var(--fs-xl); font-weight: 700; }
  .text { font-size: var(--fs-m); max-width: 60ch; }
  button {
    min-height: var(--hit);
    padding: 0 calc(var(--u) * 4);
    background: var(--accent);
    color: var(--bg);
    border: 0;
    border-radius: var(--radius);
    font-weight: 700;
    cursor: pointer;
  }
</style>
