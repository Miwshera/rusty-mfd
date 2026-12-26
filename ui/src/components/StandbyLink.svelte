<script lang="ts" module>
  /** Below this height a phone has no room for the services next to the buttons. */
  export const SHORT_PHONE = 760;
</script>

<script lang="ts">
  // The game's side of the standby screen: what RustyMFD waits for, the RSI Launcher, the
  // way for other devices and the way to the settings. "Offline" and "connecting" alternate while the game is closed, so both
  // show the same calm text.
  import ConnectDialog from './ConnectDialog.svelte';
  import Panel from './Panel.svelte';
  import RsiServices from './RsiServices.svelte';
  import { api } from '../lib/api';
  import { ICONS } from '../lib/icons';
  import { nav } from '../lib/nav.svelte';
  import { press } from '../lib/press';
  import { display } from '../lib/profile.svelte';
  import { sound } from '../lib/sound.svelte';
  import { standby } from '../lib/standby.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { t } from '../lib/i18n/index.svelte';

  const status = $derived(telemetry.snap?.status);
  const addr = $derived(standby.info?.active_addr ?? '');
  const launcher = $derived(standby.info?.launcher);
  const server = $derived(standby.info?.server);
  /** Nothing to offer: no address, and this device may not open one (the demo on the website). */
  const connectable = $derived(!!server && (server.lan_urls.length > 0 || server.can_change));
  let connecting = $state(false);
  const profile = $derived(telemetry.hello?.profile);
  const low = $derived(display.layout === 'bar' && display.height < 600);

  /** Short phones have the services on the second page (screens/phone/Standby). */
  const short = $derived(display.phone && (display.wide || display.height < SHORT_PHONE));

  const view = $derived.by(() => {
    if (telemetry.link === 'unauthorized')
      return { kind: 'token', tag: '', title: t('offline.token.title'), text: t('offline.token.text') };
    if (telemetry.link !== 'open') return { kind: 'link', tag: '', title: t('offline.link'), text: '' };
    switch (status?.state) {
      case 'auth_failed':
        return { kind: 'auth', tag: t('context.auth_failed'), title: t('offline.auth_failed'), text: status.error ?? '' };
      case 'connected':
        return { kind: 'connected', tag: t('offline.connected.title'), title: t('offline.connected.title'), text: t('offline.connected.text') };
      default:
        return { kind: 'standby', tag: t('context.standby'), title: t('standby.title'), text: addr ? t('standby.text', { addr }) : '' };
    }
  });

  let start = $state<'idle' | 'busy' | 'started'>('idle');
  let failed = $state('');
  let timer: ReturnType<typeof setTimeout> | undefined;
  $effect(() => () => clearTimeout(timer));

  async function launch() {
    if (start !== 'idle') return;
    start = 'busy';
    failed = '';
    try {
      await api.startLauncher();
      start = 'started';
      timer = setTimeout(() => (start = 'idle'), 6000);
    } catch (e) {
      start = 'idle';
      failed = t('standby.launch.failed', { message: (e as Error).message });
      void standby.load();
    }
  }
</script>

<Panel title={t('standby.link')} accent stretch>
  {#snippet aside()}{#if view.tag}<span class={['tag', { warn: view.kind === 'standby', crit: view.kind === 'auth', ok: view.kind === 'connected' }]}>{view.tag}</span>{/if}{/snippet}
  <div class={['main', { low }]}>
    <div class="title">{view.title}</div>
    {#if view.text}<p>{view.text}</p>{/if}
    {#if view.kind === 'standby'}<p class="small">{t('standby.telemetry_hint')}</p>{/if}
    {#if view.kind === 'standby' || view.kind === 'auth'}
      <div class="buttons">
        {#if view.kind === 'standby' && launcher?.found}
          <button class="primary" disabled={start !== 'idle'} {@attach press({ onpress: launch })}>
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d={ICONS.rocket} /></svg>
            <!-- Both texts share the place, so the button keeps its width. -->
            <span class="swap">
              <span class={{ off: start !== 'idle' }}>{t('standby.launch')}</span>
              <span class={{ off: start === 'idle' }}>{t('standby.launch.starting')}</span>
            </span>
          </button>
        {:else if view.kind === 'standby' && launcher?.can_change}
          <button {@attach press({ onpress: () => nav.openSettings('launcher') })}>
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d={ICONS.rocket} /></svg>
            <span>{t('standby.launch.choose')}</span>
          </button>
        {/if}
        {#if view.kind === 'standby' && connectable}
          <button {@attach press({ onpress: () => (connecting = true) })}>
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d={ICONS.phone} /></svg>
            <span>{t('standby.connect')}</span>
          </button>
        {/if}
        <button class={{ primary: view.kind === 'auth' }} {@attach press({ onpress: () => nav.openSettings('connection') })}>
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d={ICONS.sliders} /></svg>
          <span>{t('offline.open_settings')}</span>
        </button>
      </div>
      {#if view.kind === 'standby' && launcher?.found}
        <!-- Keeps its room while it has nothing to say: the screen must not jump. -->
        <div class="swap" role="status">
          <p class={['small', { off: failed || start !== 'started' }]}>{t('standby.launch.started')}</p>
          {#if failed}<p class="small error">{failed}</p>{/if}
        </div>
      {:else if failed}<p class="small error" role="status">{failed}</p>
      {:else if view.kind === 'standby' && launcher && !launcher.found && !launcher.can_change}<p class="small">{t('standby.launch.missing')}</p>{/if}
    {/if}
  </div>
  {#if telemetry.link === 'open' && !short && !display.tablet}<RsiServices />{/if}
  {#if view.kind !== 'token' && !low && !display.hand}
    <div class="facts">
      <div class="tile"><span class="lbl">{t('settings.address')}</span><span class="val">{addr || '—'}</span></div>
      <div class="tile"><span class="lbl">{t('settings.profile.title')}</span><span class="val">{profile?.name ?? '—'}</span></div>
      <div class="tile"><span class="lbl">{t('settings.alerts.title')}</span><span class={['val', { on: sound.enabled }]}>{t(sound.enabled ? 'settings.alerts.on' : 'settings.alerts.off')}</span></div>
    </div>
  {/if}
  <!-- Outside the states above: opening the server to other devices drops the connection briefly. -->
  <ConnectDialog bind:open={connecting} />
</Panel>

<style>
  .main { flex: 1; display: flex; flex-direction: column; justify-content: center; gap: calc(var(--u) * 2); container-type: inline-size; min-height: min-content; }
  .main.low { gap: calc(var(--u) * 1.2); }
  .title { font-family: var(--font-display); font-size: min(var(--fs-hero), 11cqi); font-weight: 700; line-height: 1.02; text-transform: uppercase; max-width: 16ch; text-wrap: balance; }
  :global([data-layout='bar']) .title { max-width: none; font-size: min(var(--fs-xxl), 9cqi); }
  p { margin: 0; max-width: 62ch; font-size: calc(var(--fs) * 1.1); line-height: 1.4; color: var(--muted); }
  p.small { font-size: var(--fs-s); }
  p.error { color: var(--danger); }
  .buttons { display: flex; flex-wrap: wrap; gap: calc(var(--u) * 1.6); margin-top: var(--u); }
  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 0.6em;
    min-height: calc(var(--hit) * 1.15);
    padding: 0 calc(var(--u) * 3.4);
    font-family: var(--font-display);
    font-size: calc(var(--fs) * 1.1);
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--text);
    background: var(--raised);
    border: 1px solid color-mix(in srgb, var(--muted) 45%, var(--panel));
    border-radius: calc(var(--radius) * 0.6);
    cursor: pointer;
  }
  :global([data-layout='portrait']) button { flex: 1 1 40%; }
  button.primary { color: var(--bg); background: var(--accent); border-color: var(--accent); }
  button:global([data-pressed]) { filter: brightness(1.25); }
  button:disabled { opacity: 0.65; cursor: default; }
  svg { flex: none; width: 1.4em; height: 1.4em; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .swap { display: grid; }
  .swap > * { grid-area: 1 / 1; }
  .off { visibility: hidden; }
  .facts { flex: none; display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: calc(var(--u) * 1.4); padding-top: calc(var(--u) * 1.8); border-top: 1px solid var(--line); }
  .facts .tile { display: flex; flex-direction: column; gap: calc(var(--u) * 0.4); }
  .lbl { font-family: var(--font-display); font-size: var(--fs-xs); font-weight: 600; letter-spacing: 0.1em; text-transform: uppercase; color: var(--muted); }
  .val { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .val.on { color: var(--ok-text); }
  :global([data-phone='true']) .title { max-width: none; font-size: 34px; font-weight: 600; }
  :global([data-phone='true']) p { font-size: 15px; }
  /* The first across the whole width, the others beside each other: three rows would not fit. */
  :global([data-phone='true']) button { flex: 1 1 40%; min-height: 56px; padding: 2px 10px; line-height: 1.1; }
  :global([data-phone='true']) button:first-child { flex-basis: 100%; }
  :global([data-wide='true']) .main { gap: 8px; }
  :global([data-wide='true']) .title { font-size: 28px; }
  :global([data-wide='true']) p { font-size: 14px; line-height: 1.3; }
  :global([data-wide='true']) .buttons { gap: 8px; margin: 0; }
  :global([data-wide='true']) button, :global([data-wide='true']) button:first-child { flex: 1 1 40%; min-height: 52px; padding: 2px 8px; font-size: 15px; line-height: 1.1; letter-spacing: 0.02em; }
  :global([data-tablet='true']) .title { max-width: none; font-size: calc(var(--fs) * 2.3); font-weight: 600; }
  :global([data-tablet='true']) button { flex: 1 1 40%; min-height: calc(var(--px) * 56); padding-inline: calc(var(--px) * 10); }
  :global([data-tablet='true'][data-layout='portrait']) button { flex-basis: 25%; line-height: 1.1; }
  :global([data-tall='true']) p { font-size: calc(var(--fs) * 1.3); }
  :global([data-tall='true']) p.small { font-size: calc(var(--fs) * 1.1); }
  :global([data-tall='true']) button { font-size: calc(var(--fs) * 1.25); }
  :global([data-tall='true']) .lbl { font-size: var(--fs); letter-spacing: 0.06em; }
  :global([data-tall='true']) .val { font-size: calc(var(--fs) * 1.2); }
</style>
