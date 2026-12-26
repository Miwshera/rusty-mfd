<script lang="ts">
  import Head from './phone/Head.svelte';
  import Panel from '../components/Panel.svelte';
  import QrCode from '../components/QrCode.svelte';
  import { awake } from '../lib/awake.svelte';
  import { controls, CONTROL_SETTINGS, type ControlSetting } from '../lib/controls.svelte';
  import { api } from '../lib/api';
  import { followServer } from '../lib/move';
  import { telemetry } from '../lib/telemetry.svelte';
  import { inAppWindow, openProfile } from '../lib/params';
  import { layoutFor, viewport } from '../lib/profile.svelte';
  import { sound } from '../lib/sound.svelte';
  import { i18n, LOCALES, t } from '../lib/i18n/index.svelte';
  import { rail, RAIL_SETTINGS, type RailSetting } from '../lib/rail.svelte';
  import { display } from '../lib/profile.svelte';
  import { debugBar, DEBUG_SETTINGS, type DebugSetting } from '../lib/debugbar.svelte';
  import { updates } from '../lib/update.svelte';
  import { nav } from '../lib/nav.svelte';
  import { standby } from '../lib/standby.svelte';
  import { actions } from '../lib/actions.svelte';
  import { emotes } from '../lib/emotes.svelte';
  import EmotePicker from '../components/EmotePicker.svelte';
  import type { MessageKey } from '../lib/i18n/en';
  import type { Density, DisplayProfile, Info, Layout, OnClose, ProfileEntry, Units } from '../lib/types';

  let { onabout }: { onabout?: () => void } = $props();

  let info = $state<Info | null>(null);
  let profiles = $state<ProfileEntry[]>([]);
  let message = $state<{ text: string; error?: boolean } | null>(null);

  let gameAddr = $state('');
  let passphrase = $state('');
  let remember = $state(true);
  let selected = $state('');
  let remote = $state(false);
  let port = $state<number | null>(null);
  let place = $state('');
  let launcherPath = $state('');
  let custom = $state<DisplayProfile>({
    id: 'custom', name: 'Custom', width: 1280, height: 720, touch: false, layout: 'wide', density: 'normal',
  });

  const current = $derived(telemetry.hello?.profile);
  const live = $derived(info?.mode.kind === 'live');
  const status = $derived(telemetry.snap?.status);

  async function load() {
    try {
      [info, profiles] = await Promise.all([api.info(), api.profiles()]);
      gameAddr = info.game_addr;
      remote = info.server.remote;
      port = info.server.port_in_use ?? info.server.port;
      launcherPath = info.launcher.path ?? '';
      selected = current?.id ?? info.profile;
      const c = profiles.find((p) => p.id === 'custom');
      if (c) custom = { ...c };
    } catch (e) {
      message = { text: String((e as Error).message), error: true };
    }
  }
  load();

  // The weather's state, also while a new place is looked up.
  $effect(() => standby.watch());
  const weather = $derived(standby.weather);
  let placeLoaded = false;
  $effect(() => {
    if (!weather || placeLoaded) return;
    placeLoaded = true;
    place = weather.location;
  });
  const savePlace = () =>
    run(async () => {
      await api.putConfig({ weather: { location: place } });
      await standby.load();
      place = standby.weather?.location ?? place;
    }, t('settings.msg.saved'));
  const saveLauncher = (path: string) =>
    run(async () => {
      await api.putLauncher(path);
      await standby.load();
    }, t('settings.msg.saved'));

  // A success fades after a few seconds; an error stays until the next action.
  $effect(() => {
    if (!message || message.error) return;
    const shown = message;
    const timer = setTimeout(() => message === shown && (message = null), 3500);
    return () => clearTimeout(timer);
  });

  async function run(action: () => Promise<unknown>, ok: string) {
    message = null;
    try {
      const result = (await action()) as { warning?: string | null } | undefined;
      message = result?.warning ? { text: result.warning, error: true } : { text: ok };
      await load();
    } catch (e) {
      message = { text: (e as Error).message, error: true };
    }
  }

  const connect = () =>
    run(async () => {
      if (gameAddr !== info?.game_addr) await api.putConfig({ game_addr: gameAddr });
      if (passphrase.trim()) {
        const r = await api.setPassphrase(passphrase, remember);
        passphrase = '';
        return r;
      }
      await api.reconnect();
    }, t('settings.msg.connecting'));

  const portOk = $derived(port !== null && Number.isInteger(port) && port >= 1024 && port <= 65535);
  const serverChanged = $derived(
    !!info && (remote !== info.server.remote || port !== info.server.port || info.server.port_in_use !== undefined),
  );
  const saveServer = () =>
    run(async () => {
      const from = info!.server.port;
      const now = await api.putServer({ remote, port: port! });
      followServer(from, now.port);
    }, t('settings.msg.saved'));

  const setUnits = (change: Partial<Units>) =>
    run(() => api.putConfig({ units: { ...info!.units, ...change } }), t('settings.msg.units'));

  // In the app window, a profile also sizes the window and stays for the next start;
  // in a browser it applies to this page only.
  async function useProfile(id: string) {
    if (inAppWindow) await api.windowProfile(id);
    openProfile(id);
  }

  const hideWindow = () =>
    api.windowAction({ action: 'hide' }).catch((e) => (message = { text: (e as Error).message, error: true }));

  const saveCustom = () =>
    run(async () => {
      // Exactly the size entered: filling the window is what "Auto adjust" is for.
      await api.putCustomProfile({ ...$state.snapshot(custom), fill: false });
      await useProfile('custom');
    }, t('settings.msg.saved'));

  updates.start();
  const upd = $derived(updates.status);
  const updState = $derived.by(() => {
    const s = upd?.state;
    if (!upd || !s) return null;
    if (s.kind === 'checking') return { text: t('settings.updates.checking') };
    if (s.kind === 'error') return { text: t('settings.updates.error', { message: s.message }), error: true };
    if (upd.latest && ['available', 'downloading', 'installing'].includes(s.kind))
      return { text: t('settings.updates.available', { version: upd.latest }) };
    if (s.kind === 'up_to_date') return { text: t('settings.updates.up_to_date') };
    if (!upd.checks_enabled) return { text: t('settings.updates.off') };
    return null;
  });

  const ON_CLOSE: OnClose[] = ['ask', 'tray', 'quit'];
  const LAYOUTS: Layout[] = ['bar', 'wide', 'standard', 'portrait'];
  const DENSITIES: Density[] = ['compact', 'normal', 'comfortable'];

  // Three columns on monitors, a category list with one group at a time on bar displays,
  // one scrolling column on small and portrait screens.
  type Group = 'connection' | 'standby' | 'display' | 'startup' | 'device' | 'alerts' | 'devices' | 'actions' | 'emotes' | 'updates';
  const beside = $derived(display.wide || display.tablet);
  const shape = $derived(display.hand ? 'phone' : display.layout === 'bar' ? 'bar' : display.layout === 'wide' ? 'columns' : 'column');
  // Another screen may lead to one part.
  const target = nav.target;
  nav.target = null;
  let group = $state<Group>(target === 'weather' || target === 'launcher' ? 'standby' : (target ?? 'connection'));
  // Phones: the list of groups, or one of them.
  let groupOpen = $state(target !== null);
  $effect(() => {
    if (info && target) document.getElementById(`set-${target}`)?.scrollIntoView({ block: 'center' });
  });
  // The custom display folds into the profile panel; open while it is the profile in use.
  let customOpen = $state(false);
  $effect(() => {
    if (current?.id === 'custom') customOpen = true;
  });

  const gameState = $derived(status?.state ?? 'connecting');
  const gameText = $derived(
    gameState === 'connected' ? t('settings.game.connected') : t(`context.${gameState}`),
  );
  const shared = $derived((info?.server.lan_urls.length ?? 0) > 0);
  const speedUnit = $derived(info?.units.speed === 'ms' ? 'm/s' : (info?.units.speed === 'mph' ? 'mph' : 'km/h'));
  const tempUnit = $derived(info?.units.temperature === 'fahrenheit' ? '°F' : '°C');
  const groups = $derived<{ id: Group; title: string; summary: string }[]>([
    { id: 'connection', title: t('settings.connection'), summary: `${gameText} · ${info?.game_addr ?? ''}` },
    { id: 'standby', title: t('settings.standby.title'), summary: weather?.location || t('settings.standby.no_place') },
    { id: 'display', title: t('settings.profile.title'), summary: current ? `${current.name}${current.fill ? ` · ${t(`kind.${display.kind}`)}` : ` · ${current.width}×${current.height}`}` : '' },
    ...(inAppWindow && info?.window
      ? [{ id: 'startup' as const, title: t('settings.startup.title'), summary: info.window.tray ? t(`settings.window.on_close.${info.window.on_close}`) : '' }]
      : []),
    { id: 'device', title: t('settings.group.device'), summary: `${i18n.locale.name} · ${speedUnit} · ${tempUnit}` },
    { id: 'alerts', title: t('settings.group.alerts'), summary: `${t(sound.enabled ? 'settings.alerts.on' : 'settings.alerts.off')}` },
    { id: 'devices', title: t('settings.devices.title'), summary: t(shared ? 'settings.devices.shared' : 'settings.devices.local_only') },
    { id: 'actions', title: t('settings.actions.title'), summary: t(actions.info?.enabled ? 'settings.actions.on' : 'settings.actions.off') },
    { id: 'emotes', title: t('settings.emotes.title'), summary: emotes.favourites.map((e) => t(`emote.${e}` as MessageKey)).join(', ') },
    { id: 'updates', title: t('settings.updates.title'), summary: `${t('settings.updates.version')} ${upd?.current ?? info?.version ?? ''}${updState ? ` · ${updState.text}` : ''}` },
  ]);

  // Where the computer that runs RustyMFD finds this screen in its own browser.
  const hostAddr = $derived(`http://127.0.0.1:${info?.server.port ?? 2943}/`);

  // Copy a token or address; the clipboard API needs a secure page (this computer), so
  // other devices fall back to selecting the text.
  let copied = $state<string | null>(null);
  // The QR code, link or token that shows, one at a time. All of them give access, and this screen
  // may be in a stream: so only after a press.
  let revealed = $state<string | null>(null);
  const replaceToken = () => {
    revealed = null;
    return run(api.replaceToken, t('settings.msg.token'));
  };
  async function copy(text: string, el: HTMLElement | null) {
    try {
      await navigator.clipboard.writeText(text);
      copied = text;
      setTimeout(() => (copied = copied === text ? null : copied), 1500);
    } catch {
      if (el) getSelection()?.selectAllChildren(el);
    }
  }
</script>

<!-- The groups of settings; the layout below places them. -->
{#snippet connectionPanel()}
  <Panel title={t('settings.connection')}>
    {#snippet aside()}<span class="state {gameState}">{t('settings.game')} {gameText}</span>{/snippet}
    {#if info && !live}
      <p class="muted">{t('settings.source', { kind: info.mode.kind, name: 'name' in info.mode ? info.mode.name : '' })}</p>
    {:else}
      <label>{t('settings.address')} <input bind:value={gameAddr} placeholder="127.0.0.1:2942" spellcheck="false" /></label>
      <label>{t('settings.passphrase')}
        <input type="password" bind:value={passphrase} autocomplete="off"
          placeholder={info?.has_passphrase ? t('settings.passphrase.stored') : ''} />
        <span class="hint">{t('settings.passphrase.where')}</span>
      </label>
      <label class="check"><input type="checkbox" bind:checked={remember} /> {t('settings.remember')}</label>
      <div class="row">
        <button class="primary" onclick={connect}>{t('settings.connect')}</button>
        {#if info?.has_passphrase}
          <button onclick={() => run(api.forgetPassphrase, t('settings.msg.forgotten'))}>{t('settings.forget')}</button>
        {/if}
      </div>
      <!-- Below the fields, so that they never move. A closed game needs no text: the header says it. -->
      {#if status?.error && gameState === 'auth_failed'}<p class="msg error">{status.error}</p>{/if}
    {/if}
  </Panel>
{/snippet}

{#snippet standbyPanel()}
  <Panel title={t('settings.standby.title')}>
    <label id="set-weather">{t('settings.standby.place')}
      <input bind:value={place} maxlength="100" placeholder={t('settings.standby.place_example')} spellcheck="false"
        onkeydown={(e) => e.key === 'Enter' && savePlace()} />
    </label>
    <div class="row">
      <button class="primary" disabled={place.trim() === (weather?.location ?? '')} onclick={savePlace}>{t('settings.standby.save_place')}</button>
      {#if weather?.location}
        <button onclick={() => { place = ''; savePlace(); }}>{t('settings.standby.no_weather')}</button>
      {/if}
    </div>
    {#if weather?.location}
      {#if weather.error === 'not_found'}<p class="msg error">{t('weather.not_found', { place: weather.location })}</p>
      {:else if weather.error}<p class="msg error">{t('weather.unavailable')}</p>
      {:else if weather.report?.place}<p class="msg">{t('settings.standby.found', { place: weather.report.place })}</p>
      {:else}<p class="hint">{t('weather.loading')}</p>{/if}
    {/if}
    <p class="hint">{t('settings.standby.privacy')}</p>
    {#if standby.rsi}
      <label class="check">
        <input
          type="checkbox"
          checked={standby.rsi.show}
          onchange={(e) => run(async () => { await api.putConfig({ rsi_status: { show: e.currentTarget.checked } }); await standby.loadRsi(); }, t('settings.msg.saved'))}
        />
        {t('settings.standby.rsi')}
      </label>
      <p class="hint">{t('settings.standby.rsi_hint')}</p>
    {/if}
    {#if info}
      {#if info.launcher.can_change}
        <label id="set-launcher">{t('settings.launcher.path')}
          <input bind:value={launcherPath} spellcheck="false" onkeydown={(e) => e.key === 'Enter' && saveLauncher(launcherPath)} />
        </label>
        <div class="row">
          <button class="primary" disabled={launcherPath.trim() === (info.launcher.path ?? '')} onclick={() => saveLauncher(launcherPath)}>{t('settings.launcher.save')}</button>
          {#if !info.launcher.default}
            <button onclick={() => saveLauncher('')}>{t('settings.launcher.default')}</button>
          {/if}
        </div>
      {/if}
      <p class={['msg', { error: !info.launcher.found }]}>{t(info.launcher.found ? 'settings.launcher.found' : 'settings.launcher.missing')}</p>
      {#if !info.launcher.can_change}<p class="hint">{t('settings.launcher.host_only', { addr: hostAddr })}</p>{/if}
      <p class="hint">{t('settings.launcher.hint')}</p>
    {/if}
  </Panel>
{/snippet}

{#snippet displayPanel()}
  <Panel title={t('settings.profile.title')}>
    {#snippet aside()}{#if current}<span class="info">{current.name}</span>{/if}{/snippet}
    <p>{t('settings.profile.device')} <b>{current?.name ?? '—'}</b> <span class="muted">({current?.fill ? `${viewport.width}×${viewport.height}` : `${current?.width}×${current?.height}`}{current?.touch ? `, ${t('settings.profile.touch')}` : ''})</span></p>
    <label>{t('settings.profile.label')}
      <select bind:value={selected}>
        {#each profiles as p (p.id)}
          <!-- An auto-adjusting profile takes the window's size: no resolution to show. -->
          <option value={p.id}>{p.name}{p.fill ? '' : ` · ${p.width}×${p.height}`}{p.touch ? ` · ${t('settings.profile.touch')}` : ''}</option>
        {/each}
      </select>
    </label>
    <div class="row">
      <button class="primary" onclick={() => run(() => useProfile(selected), t('settings.msg.saved'))}>{t('settings.profile.use')}</button>
      {#if !inAppWindow}
        <button onclick={() => run(() => api.putConfig({ profile: selected }), t('settings.msg.default_profile'))}>{t('settings.profile.default')}</button>
      {/if}
    </div>
    <p class="hint">{t(inAppWindow ? 'settings.profile.hint_app' : 'settings.profile.hint')}</p>
    {#if inAppWindow && info?.window}
      <label class="check opt">
        <input
          type="checkbox"
          checked={info.window.fullscreen}
          onchange={(e) => run(() => api.windowFullscreen(e.currentTarget.checked), t('settings.msg.saved'))}
        />
        <span>{t('settings.window.fullscreen')}</span>
        <span class="hint">{t('settings.window.fullscreen_hint')}</span>
      </label>
      {#if info.window.tray}
        <!-- Fullscreen has no title bar to minimize with. -->
        <div class="row"><button onclick={hideWindow}>{t('settings.window.hide')}</button></div>
      {/if}
      <label class="check opt">
        <input
          type="checkbox"
          checked={info.window.always_on_top}
          onchange={(e) => run(() => api.windowOnTop(e.currentTarget.checked), t('settings.msg.saved'))}
        />
        <span>{t('settings.window.on_top')}</span>
        <span class="hint">{t('settings.window.on_top_hint')}</span>
      </label>
      <label class="check opt">
        <input
          type="checkbox"
          checked={!info.window.tap_takes_focus}
          onchange={(e) => run(() => api.windowTapFocus(!e.currentTarget.checked), t('settings.msg.saved'))}
        />
        <span>{t('settings.window.game_focus')}</span>
        <span class="hint">{t('settings.window.game_focus_hint')}</span>
      </label>
    {/if}
    {#if awake.available}
      {#if awake.unsupported}<p class="hint">{t('settings.awake.apple')}</p>
      {:else}
        <label class={['check', { opt: inAppWindow }]}>
          <input type="checkbox" checked={awake.setting} onchange={(e) => awake.set(e.currentTarget.checked)} />
          <span>{t('settings.awake')}</span>
          {#if inAppWindow}<span class="hint">{t('settings.awake.computer')}</span>{/if}
        </label>
      {/if}
    {/if}
    <button class="fold" aria-expanded={customOpen} onclick={() => (customOpen = !customOpen)}>
      <span>{t('settings.custom.title')}</span>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
    </button>
    {#if customOpen}
      <div class="cols">
        <label>{t('settings.custom.width')} <input type="number" min="120" max="7680" bind:value={custom.width} /></label>
        <label>{t('settings.custom.height')} <input type="number" min="120" max="7680" bind:value={custom.height} /></label>
        <label>{t('settings.custom.layout')}
          <select bind:value={custom.layout}>
            {#each LAYOUTS as l (l)}<option value={l}>{t(`settings.layout.${l}`)}</option>{/each}
          </select>
        </label>
        <label>{t('settings.custom.density')}
          <select bind:value={custom.density}>
            {#each DENSITIES as d (d)}<option value={d}>{t(`settings.density.${d}`)}</option>{/each}
          </select>
        </label>
      </div>
      <label class="check"><input type="checkbox" bind:checked={custom.touch} /> {t('settings.custom.touch')}</label>
      <div class="row">
        <button onclick={() => (custom.layout = layoutFor(custom.width, custom.height))}>{t('settings.custom.from_size')}</button>
        <button class="primary" onclick={saveCustom}>{t('settings.custom.save')}</button>
      </div>
    {/if}
  </Panel>
{/snippet}

<!-- Only in the app window. -->
{#snippet startupPanel()}
  {#if inAppWindow && info?.window}
    <Panel title={t('settings.startup.title')}>
      {#if info.window.autostart !== undefined}
        <label class="check opt">
          <input
            type="checkbox"
            checked={info.window.autostart}
            onchange={(e) => run(() => api.windowAutostart(e.currentTarget.checked), t('settings.msg.saved'))}
          />
          <span>{t('settings.window.autostart')}</span>
          <span class="hint">{t('settings.window.autostart_hint')}</span>
        </label>
      {/if}
      {#if info.window.tray}
        <label class="check opt">
          <input
            type="checkbox"
            checked={info.window.start_minimized}
            onchange={(e) => run(() => api.windowTray({ start_minimized: e.currentTarget.checked }), t('settings.msg.saved'))}
          />
          <span>{t('settings.window.start_minimized')}</span>
          <span class="hint">{t('settings.window.tray_hint')}</span>
        </label>
        <label>{t('settings.window.on_close')}
          <select value={info.window.on_close} onchange={(e) => run(() => api.windowTray({ on_close: e.currentTarget.value as OnClose }), t('settings.msg.saved'))}>
            {#each ON_CLOSE as c (c)}<option value={c}>{t(`settings.window.on_close.${c}`)}</option>{/each}
          </select>
        </label>
      {:else}
        <p class="hint">{t('settings.window.no_tray')}</p>
      {/if}
    </Panel>
  {/if}
{/snippet}

{#snippet devicePanel()}
  <Panel title={t('settings.device.title')}>
    <div class="cols">
      <label>{t('settings.language')}
        <select value={i18n.locale.id} onchange={(e) => i18n.set(e.currentTarget.value)}>
          {#each LOCALES as l (l.id)}<option value={l.id}>{l.name}</option>{/each}
        </select>
      </label>
      {#if !display.phone}
      <label>{t('settings.rail')}
        <select value={rail.setting} onchange={(e) => rail.set(e.currentTarget.value as RailSetting)}>
          {#each RAIL_SETTINGS as r (r)}<option value={r}>{t(`settings.rail.${r}`)}</option>{/each}
        </select>
      </label>
      {/if}
    </div>
    <p class="hint">{t('settings.language.hint')}</p>
    {#if !display.phone}<p class="hint">{t('settings.rail.hint')}</p>{/if}
    <label>{t('settings.debug')}
      <select value={debugBar.setting} onchange={(e) => debugBar.set(e.currentTarget.value as DebugSetting)}>
        {#each DEBUG_SETTINGS as d (d)}<option value={d}>{t(`settings.debug.${d}`)}</option>{/each}
      </select>
    </label>
    <p class="hint">{t('settings.debug.hint')}</p>
    <label>{t('settings.controls')}
      <select value={controls.setting} onchange={(e) => controls.set(e.currentTarget.value as ControlSetting)}>
        {#each CONTROL_SETTINGS as c (c)}<option value={c}>{t(`settings.controls.${c}`)}</option>{/each}
      </select>
    </label>
    <p class="hint">{t('settings.controls.hint')}</p>
  </Panel>
{/snippet}

{#snippet unitsPanel()}
  <Panel title={t('settings.units.title')}>
    {#if info}
      <div class="cols">
        <label>{t('settings.units.speed')}
          <select value={info.units.speed} onchange={(e) => setUnits({ speed: e.currentTarget.value as Units['speed'] })}>
            <option value="kmh">km/h</option>
            <option value="mph">mph</option>
            <option value="ms">{t('settings.units.ms')}</option>
          </select>
        </label>
        <label>{t('settings.units.temperature')}
          <select value={info.units.temperature} onchange={(e) => setUnits({ temperature: e.currentTarget.value as Units['temperature'] })}>
            <option value="celsius">°C</option>
            <option value="fahrenheit">°F</option>
          </select>
        </label>
      </div>
    {/if}
    <p class="hint">{t('settings.units.hint')}</p>
    <code class="box">/ws?speed=mph&amp;temperature=fahrenheit</code>
  </Panel>
{/snippet}

{#snippet alertsPanel()}
  <Panel title={t('settings.alerts.title')}>
    <label class="check">
      <input type="checkbox" checked={sound.enabled} onchange={(e) => sound.set(e.currentTarget.checked)} />
      {t('settings.alerts.sound')}
    </label>
    <div class="row">
      <button onclick={() => sound.warning()}>{t('settings.alerts.test_warning')}</button>
      <button onclick={() => sound.critical()}>{t('settings.alerts.test_alarm')}</button>
    </div>
    <p class="hint">{t('settings.alerts.hint')}</p>
  </Panel>
{/snippet}

{#snippet copyBox(text: string, label: string)}
  <div class="copy">
    <code class="box">{text}</code>
    <button onclick={(e) => copy(text, e.currentTarget.previousElementSibling as HTMLElement)} aria-label={`${t('settings.copy')}: ${label}`}>
      {copied === text ? t('settings.copied') : t('settings.copy')}
    </button>
  </div>
{/snippet}

{#snippet reveal(what: string, show: MessageKey, hide: MessageKey, about?: string)}
  {const open = $derived(revealed === what)}
  <button aria-expanded={open} aria-label={about && `${t(open ? hide : show)}: ${about}`} onclick={() => (revealed = open ? null : what)}>{t(open ? hide : show)}</button>
{/snippet}

{#snippet devicesPanel()}
  <Panel title={t('settings.devices.title')}>
    {#snippet aside()}<span class={['state', { on: shared }]}>{t(shared ? 'settings.devices.shared' : 'settings.devices.local_only')}</span>{/snippet}
    {#if info}
      {#if info.server.port_in_use !== undefined}
        <p class="msg error">{t('settings.devices.port_in_use', { port: info.server.port_in_use, now: info.server.port })}</p>
      {/if}
      {#if info.server.can_change}
        <label class="check" id="set-devices"><input type="checkbox" bind:checked={remote} /> {t('settings.devices.allow')}</label>
        <div class="row end">
          <label>{t('settings.devices.port')} <input type="number" min="1024" max="65535" bind:value={port} /></label>
          <button class="primary" disabled={!portOk || !serverChanged} onclick={saveServer}>{t('settings.devices.apply')}</button>
        </div>
        <p class="hint">{t('settings.devices.hint')}</p>
        {#if remote}<p class="hint warn">{t('settings.devices.firewall')}</p>{/if}
      {:else}
        <p class="hint">{t('settings.devices.host_only', { addr: hostAddr })}</p>
      {/if}
      {#if shared}
        <p>{t('settings.devices.open')}</p>
        {#each info.server.lan_urls as url (url)}
          {const host = new URL(url).host}
          <div class="row">
            <code class="host">{host}</code>
            {@render reveal(`qr ${host}`, 'settings.devices.qr', 'settings.devices.qr_hide', host)}
            {@render reveal(`link ${host}`, 'settings.devices.link', 'settings.devices.link_hide', host)}
          </div>
          {#if revealed === `qr ${host}`}
            <QrCode text={url} label={t('settings.devices.qr')} />
            <p class="hint">{t('settings.devices.qr_hint')}</p>
          {:else if revealed === `link ${host}`}
            {@render copyBox(url, t('settings.devices.link'))}
            <p class="hint">{t('settings.devices.link_hint')}</p>
          {/if}
        {/each}
        <div class="row">
          {@render reveal('token', 'settings.devices.token', 'settings.devices.token_hide')}
          {#if info.server.can_change}{@render reveal('new', 'settings.devices.token_new', 'settings.cancel')}{/if}
        </div>
        {#if revealed === 'token'}
          {@render copyBox(info.server.token, t('settings.devices.token'))}
        {:else if revealed === 'new'}
          <p class="hint warn">{t('settings.devices.token_new_hint')}</p>
          <div class="row"><button class="primary" onclick={replaceToken}>{t('settings.devices.token_replace')}</button></div>
        {/if}
      {:else}
        <p>{t('settings.devices.local')}</p>
      {/if}
    {/if}
  </Panel>
{/snippet}

{#snippet actionsPanel()}
  {const a = $derived(actions.info)}
  <Panel title={t('settings.actions.title')}>
    {#snippet aside()}<span class={['state', { on: a?.enabled }]}>{t(a?.enabled ? 'settings.actions.on' : 'settings.actions.off')}</span>{/snippet}
    <p>{t('settings.actions.what')}</p>
    {#if a?.can_enable}
      <label class="check">
        <input
          type="checkbox"
          checked={a.enabled}
          onchange={(e) => run(() => actions.setEnabled(e.currentTarget.checked), t('settings.msg.saved'))}
        />
        {t('settings.actions.enable')}
      </label>
      {#if a.enabled && !controls.shown}<p class="hint warn">{t('settings.actions.hidden_here')}</p>{/if}
    {:else if a}
      <p class="hint">{t('settings.actions.local_only', { addr: hostAddr })}</p>
    {/if}
    {#if a?.enabled}
      <p class={['hint', { warn: !a.game }]}>
        {a.game ? t('settings.actions.offered', { n: a.available.length }) : t('settings.actions.game_off')}
      </p>
    {:else}
      <p class="hint">{t('settings.actions.game_setting')}</p>
    {/if}
    <p class="hint warn">{t('settings.actions.trust')}</p>
  </Panel>
{/snippet}

{#snippet emotesPanel()}
  <EmotePicker onerror={(text) => (message = text === null ? null : { text, error: true })} />
{/snippet}

{#snippet updatesPanel()}
  <Panel title={t('settings.updates.title')}>
    {#snippet aside()}<span class="version">{t('settings.updates.version')} {upd?.current ?? info?.version ?? ''}</span>{/snippet}
    {#if upd}
      <label class="check">
        <input
          type="checkbox"
          checked={upd.checks_enabled}
          onchange={(e) => run(() => updates.setChecks(e.currentTarget.checked), t('settings.msg.saved'))}
        />
        {t('settings.updates.auto')}
      </label>
      <div class="row spread">
        {#if updState}<span class={['msg', { error: updState.error }]}>{updState.text}</span>{:else}<span></span>{/if}
        <div class="row">
          {#if upd.latest && upd.state.kind === 'available'}
            <a class="button" href={upd.release_url} target="_blank" rel="noopener noreferrer">{t('update.notes')}</a>
          {/if}
          <button onclick={() => updates.check()} disabled={updates.busy}>{t('settings.updates.check')}</button>
        </div>
      </div>
    {/if}
    <p class="hint">{t('settings.updates.privacy')}</p>
  </Panel>
{/snippet}

{#snippet groupPanels()}
  {#if group === 'connection'}{@render connectionPanel()}
  {:else if group === 'standby'}{@render standbyPanel()}
  {:else if group === 'display'}{@render displayPanel()}
  {:else if group === 'startup'}{@render startupPanel()}
  {:else if group === 'device'}{@render devicePanel()}{@render unitsPanel()}
  {:else if group === 'alerts'}{@render alertsPanel()}
  {:else if group === 'devices'}{@render devicesPanel()}
  {:else if group === 'actions'}{@render actionsPanel()}
  {:else if group === 'emotes'}{@render emotesPanel()}
  {:else}{@render updatesPanel()}
  {/if}
{/snippet}

{#if shape === 'phone'}
  <!-- Upright one after the other, on its side beside each other. -->
  <div class={['settings', 'phone', { beside: beside }]}>
    {#if beside || !groupOpen}
      <div class="pane">
        <Head title={t('rail.setup')}>
          {#if onabout}<button class="about" onclick={onabout} aria-label={t('about.open')}><svg viewBox="0 0 24 24"><path d="M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M12 11v6M12 7.5v.5" /></svg></button>{/if}
        </Head>
        <nav class="plist">
          {#each groups as g (g.id)}
            <button class={{ current: beside && group === g.id }} onclick={() => ((group = g.id), (groupOpen = true))}>
              <span class="ptext"><span class="ptitle">{g.title}</span><span class="psum">{g.summary}</span></span>
              <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 5l7 7-7 7" /></svg>
            </button>
          {/each}
        </nav>
      </div>
    {/if}
    {#if beside || groupOpen}
      <div class="pane">
        {#if !beside}<Head title={groups.find((g) => g.id === group)?.title ?? ''} onback={() => (groupOpen = false)} />{/if}
        {#key group}<div class="column">{@render groupPanels()}</div>{/key}
      </div>
    {/if}
  </div>
{:else if shape === 'bar'}
  <!-- Bar displays: the groups as a list, one group's settings beside it. -->
  <div class="settings bar">
    <nav class="groups">
      {#each groups as g (g.id)}
        <button class={['group', { active: group === g.id }]} onclick={() => (group = g.id)}>
          <span class="gtitle">{g.title}</span>
          <span class="gsum">{g.summary}</span>
        </button>
      {/each}
    </nav>
    <div class={['detail', { two: group === 'display' }]}>
      {@render groupPanels()}
    </div>
  </div>
{:else if shape === 'columns'}
  <div class="settings columns">
    <div class="col">{@render connectionPanel()}{@render actionsPanel()}{@render emotesPanel()}{@render devicesPanel()}</div>
    <div class="col">{@render displayPanel()}{@render devicePanel()}{@render unitsPanel()}</div>
    <div class="col">{@render standbyPanel()}{@render startupPanel()}{@render alertsPanel()}{@render updatesPanel()}</div>
  </div>
{:else}
  <div class="settings column">
    {@render connectionPanel()}
    {@render actionsPanel()}
    {@render emotesPanel()}
    {@render standbyPanel()}
    {@render displayPanel()}
    {@render startupPanel()}
    {@render devicePanel()}
    {@render unitsPanel()}
    {@render alertsPanel()}
    {@render devicesPanel()}
    {@render updatesPanel()}
  </div>
{/if}

<!-- The outcome of the last action, wherever on this screen it came from. -->
{#if message}
  <div class={['toast', { error: message.error }]} role="status">{message.text}</div>
{/if}

<style>
  /* Layouts */
  .settings { height: 100%; min-height: 0; font-size: var(--fs); }
  .columns {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: calc(var(--gap) * 1.5);
    align-items: start;
    overflow-y: auto;
  }
  .col, .column { display: flex; flex-direction: column; gap: calc(var(--gap) * 1.5); }
  .column { overflow-y: auto; overscroll-behavior: contain; }
  .bar { display: flex; gap: var(--gap); }
  .groups {
    flex: 0 0 calc(var(--fs) * 19);
    display: flex;
    flex-direction: column;
    gap: calc(var(--u) * 0.4);
    padding: var(--u);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    overflow-y: auto;
  }
  .group {
    flex-direction: column;
    align-items: flex-start;
    gap: calc(var(--u) * 0.3);
    padding: calc(var(--u) * 1.2) calc(var(--u) * 1.6);
    background: none;
    border-color: transparent;
    text-align: left;
    text-transform: none;
    letter-spacing: 0;
  }
  .group.active { border-color: var(--accent); background: var(--raised); }
  .gtitle { font-family: var(--font-display); font-size: var(--fs-m); font-weight: 700; letter-spacing: 0.06em; text-transform: uppercase; color: var(--text); }
  .gsum { font-family: var(--font-display); font-size: var(--fs-s); font-weight: 600; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 100%; }
  .group.active .gsum { color: var(--accent-text); }
  .detail { flex: 1; min-width: 0; display: flex; gap: var(--gap); }
  .detail > :global(.panel) { flex: 1; overflow-y: auto; }

  /* Panels: as tall as their content (the column scrolls), a line under the title. */
  .col > :global(.panel), .column > :global(.panel) { flex: none; overflow: visible; }
  .settings :global(.panel) { padding: calc(var(--pad) * 1.6); }
  .settings :global(.panel header) {
    margin-bottom: calc(var(--u) * 2);
    padding-bottom: calc(var(--u) * 1.6);
    border-bottom: 1px solid var(--line);
  }
  .settings :global(.panel .body) { gap: calc(var(--u) * 2); }
  p { margin: 0; font-size: var(--fs-m); line-height: 1.45; }
  .muted { color: var(--muted); }
  .hint { font-size: var(--fs-s); font-weight: 500; color: var(--muted); line-height: 1.45; }
  .hint.warn { color: var(--accent-text); }
  .state { font-family: var(--font-display); font-size: var(--fs-s); font-weight: 600; letter-spacing: 0.1em; text-transform: uppercase; color: var(--muted); }
  .state.on { color: var(--accent-text); }
  label, .lbl {
    display: flex;
    flex-direction: column;
    gap: calc(var(--u) * 0.6);
    font-family: var(--font-display);
    font-size: var(--fs-s);
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--muted);
  }
  label .hint { font-family: var(--font-body); text-transform: none; letter-spacing: 0; }
  label.check {
    flex-direction: row;
    align-items: center;
    gap: calc(var(--u) * 1.4);
    font-family: var(--font-body);
    font-size: var(--fs-m);
    font-weight: 500;
    letter-spacing: 0;
    text-transform: none;
    color: var(--text);
  }
  /* A check box with its explanation under it. */
  label.opt { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: calc(var(--u) * 2) calc(var(--u) * 1.4); }
  label.opt .hint { grid-column: 1 / -1; }
  /* High bars: every check box is a tile of touch size, the display settings in two columns. */
  :global([data-tall='true']) label.check { min-height: var(--hit); padding: var(--u) calc(var(--u) * 1.8); background: var(--raised); border: 1px solid var(--line); border-radius: calc(var(--radius) * 0.6); }
  :global([data-tall='true']) label.opt { row-gap: calc(var(--u) * 0.3); }
  :global([data-tall='true']) label.opt .hint { grid-column: 2; }
  :global([data-tall='true']) .detail.two > :global(.panel > .body) { display: block; columns: 2; column-gap: calc(var(--u) * 3); }
  :global([data-tall='true']) .detail.two > :global(.panel > .body > *) { break-inside: avoid; margin-bottom: calc(var(--u) * 1.4); }
  input:not([type='checkbox']), select {
    min-height: var(--hit);
    padding: 0 calc(var(--u) * 1.6);
    background: var(--track);
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.5);
    font-family: var(--font-body);
    font-size: var(--fs-m);
    letter-spacing: 0;
    text-transform: none;
    color: var(--text);
    user-select: text;
    -webkit-user-select: text;
  }
  input::placeholder { color: var(--muted); }
  input[type='checkbox'] { width: 1.35em; height: 1.35em; accent-color: var(--accent); flex: none; }
  input:focus, select:focus { outline: 1px solid var(--accent); }
  .cols { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: calc(var(--u) * 1.8); }
  .row { display: flex; align-items: center; gap: calc(var(--u) * 1.6); flex-wrap: wrap; }
  .row.end { align-items: flex-end; }
  .host { min-width: 11em; font-size: var(--fs-m); color: var(--text); }
  /* A line of its own, so that both buttons stand side by side. */
  :global([data-phone='true']) .host { flex-basis: 100%; }
  .spread { justify-content: space-between; }
  button, a.button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-height: var(--hit);
    padding: 0 calc(var(--u) * 2.6);
    font-family: var(--font-display);
    font-size: var(--fs-m);
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    text-decoration: none;
    color: var(--text);
    background: var(--panel);
    border: 1px solid color-mix(in srgb, var(--muted) 35%, var(--line));
    border-radius: calc(var(--radius) * 0.5);
    cursor: pointer;
  }
  button:hover, a.button:hover { border-color: var(--muted); }
  button.primary { background: var(--accent); border-color: var(--accent); color: var(--bg); }
  button:disabled { opacity: 0.5; cursor: default; }
  .fold {
    justify-content: space-between;
    padding: calc(var(--u) * 1.4) 0 0;
    min-height: 0;
    background: none;
    border: 0;
    border-top: 1px solid var(--line);
    border-radius: 0;
    color: var(--muted);
    font-size: var(--fs-s);
    letter-spacing: 0.08em;
  }
  :global([data-tall='true']) .fold { min-height: var(--hit); }
  .fold svg { width: 1.4em; height: 1.4em; fill: none; stroke: currentColor; stroke-width: 2; transition: transform 120ms; }
  .fold[aria-expanded='true'] svg { transform: rotate(180deg); }
  .msg { font-size: var(--fs-m); color: var(--ok); }
  .toast {
    position: absolute;
    z-index: 5;
    bottom: var(--gap);
    left: 50%;
    transform: translateX(-50%);
    padding: calc(var(--u) * 1) calc(var(--u) * 2.4);
    background: var(--raised);
    border: 1px solid color-mix(in srgb, var(--ok) 55%, var(--line));
    border-radius: calc(var(--radius) * 0.6);
    box-shadow: 0 4px 18px rgb(0 0 0 / 0.5);
    color: var(--ok);
    font-size: var(--fs-m);
  }
  .toast.error { border-color: color-mix(in srgb, var(--danger) 55%, var(--line)); color: var(--danger); }
  .msg.error { color: var(--danger); }
  /* Header asides */
  .state, .info, .version { font-family: var(--font-display); font-size: var(--fs-s); font-weight: 600; letter-spacing: 0.04em; white-space: nowrap; }
  .state::before { content: ''; display: inline-block; width: 0.55em; height: 0.55em; margin-right: 0.45em; border-radius: 50%; background: currentColor; vertical-align: 0.08em; }
  .state.connected { color: var(--ok); }
  .state.connecting { color: var(--warn); animation: working 1.2s ease-in-out infinite; }
  @keyframes working { 50% { opacity: 0.35; } }
  @media (prefers-reduced-motion: reduce) { .state.connecting { animation: none; } }
  .state.auth_failed, .state.offline { color: var(--crit); }
  .info { color: var(--info); }
  .version { color: var(--text); }
  code, .box { font-family: ui-monospace, 'Cascadia Mono', monospace; font-size: var(--fs-s); }
  .box {
    display: block;
    padding: calc(var(--u) * 1.1) calc(var(--u) * 1.4);
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.5);
    color: var(--info);
    word-break: break-all;
    user-select: all;
    -webkit-user-select: all;
  }
  .copy { display: flex; align-items: stretch; gap: var(--u); }
  .copy .box { flex: 1; min-width: 0; color: var(--text); display: flex; align-items: center; }
  .copy button { min-height: 0; padding: 0 calc(var(--u) * 1.8); font-size: var(--fs-s); }
  :global([data-tall='true']) .copy button { min-height: var(--hit); }
  /* Phones: a list of large rows, and one group at a time below its title. */
  .phone, .pane { display: flex; flex-direction: column; gap: 8px; min-width: 0; min-height: 0; }
  .pane { flex: 1; }
  .phone.beside { display: grid; grid-template-columns: minmax(0, 0.7fr) minmax(0, 1fr); }
  :global([data-tablet='true']) .phone.beside { grid-template-columns: minmax(0, 0.45fr) minmax(0, 1fr); }
  .plist .current { border-color: var(--accent); background: color-mix(in srgb, var(--accent) 12%, var(--panel)); }
  .plist .current .ptitle { color: var(--accent-text); }
  .phone .column, .plist { flex: 1; min-height: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 8px; }
  .phone svg { flex: none; width: 22px; height: 22px; fill: none; stroke: var(--muted); stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .plist button { flex: none; justify-content: space-between; gap: 12px; min-height: 64px; padding: 8px 12px; text-align: left; text-transform: none; letter-spacing: 0; border-color: var(--line); border-radius: 10px; }
  .ptext { display: flex; flex-direction: column; gap: 3px; min-width: 0; font-family: var(--font-body); }
  .ptitle { font-size: 18px; font-weight: 600; }
  .psum { font-size: 14px; font-weight: 500; color: var(--muted); line-height: 1.25; }
  .about { width: 52px; padding: 0; margin-right: -12px; border: 0; background: none; }
  :global([data-phone='true']) .cols { grid-template-columns: minmax(0, 1fr); }
  :global([data-hand='true']) label.check { min-height: 52px; }
  :global([data-hand='true']) input:not([type='checkbox']), :global([data-hand='true']) select { font-size: 16px; min-width: 0; max-width: 100%; }
  :global([data-hand='true']) .copy button { min-height: 52px; }
  :global([data-hand='true']) [aria-expanded] { min-height: 52px; }
</style>
