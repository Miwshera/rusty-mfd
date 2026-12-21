<script lang="ts">
  import Panel from '../components/Panel.svelte';
  import { api } from '../lib/api';
  import { telemetry } from '../lib/telemetry.svelte';
  import { inAppWindow, openProfile } from '../lib/params';
  import { layoutFor, viewport } from '../lib/profile.svelte';
  import { sound } from '../lib/sound.svelte';
  import { i18n, LOCALES, t } from '../lib/i18n/index.svelte';
  import { rail, RAIL_SETTINGS, type RailSetting } from '../lib/rail.svelte';
  import { updates } from '../lib/update.svelte';
  import type { Density, DisplayProfile, Info, Layout, ProfileEntry, Units } from '../lib/types';

  let info = $state<Info | null>(null);
  let profiles = $state<ProfileEntry[]>([]);
  let message = $state<{ text: string; error?: boolean } | null>(null);

  let gameAddr = $state('');
  let passphrase = $state('');
  let remember = $state(true);
  let selected = $state('');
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
      selected = current?.id ?? info.profile;
      const c = profiles.find((p) => p.id === 'custom');
      if (c) custom = { ...c };
    } catch (e) {
      message = { text: String((e as Error).message), error: true };
    }
  }
  load();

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

  const setUnits = (change: Partial<Units>) =>
    run(() => api.putConfig({ units: { ...info!.units, ...change } }), t('settings.msg.units'));

  // In the app window, a profile also sizes the window and stays for the next start;
  // in a browser it applies to this page only.
  async function useProfile(id: string) {
    if (inAppWindow) await api.windowProfile(id);
    openProfile(id);
  }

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

  const LAYOUTS: Layout[] = ['bar', 'wide', 'standard', 'portrait'];
  const DENSITIES: Density[] = ['compact', 'normal', 'comfortable'];
</script>

<div class="panels settings">
  <Panel title={t('settings.connection')}>
    <div class="scroll">
      {#if info && !live}
        <p class="muted">{t('settings.source', { kind: info.mode.kind, name: 'name' in info.mode ? info.mode.name : '' })}</p>
      {:else}
        <p class="status {status?.state ?? ''}">{t('settings.game')} <b>{status?.state ?? '—'}</b></p>
        <label>{t('settings.address')} <input bind:value={gameAddr} placeholder="127.0.0.1:2942" spellcheck="false" /></label>
        <label>{t('settings.passphrase')}
          <input type="password" bind:value={passphrase} autocomplete="off"
            placeholder={info?.has_passphrase ? t('settings.passphrase.stored') : t('settings.passphrase.where')} />
        </label>
        <label class="check"><input type="checkbox" bind:checked={remember} /> {t('settings.remember')}</label>
        <div class="row">
          <button class="primary" onclick={connect}>{t('settings.connect')}</button>
          {#if info?.has_passphrase}
            <button onclick={() => run(api.forgetPassphrase, t('settings.msg.forgotten'))}>{t('settings.forget')}</button>
          {/if}
        </div>
      {/if}
      {#if message}<p class={["msg", { error: message.error }]}>{message.text}</p>{/if}
    </div>
  </Panel>

  <Panel title={t('settings.profile.title')}>
    <div class="scroll">
      <p class="muted">{t('settings.profile.device')} <b>{current?.name ?? '—'}</b> ({current?.fill ? `${viewport.width}×${viewport.height}` : `${current?.width}×${current?.height}`}{current?.touch ? `, ${t('settings.profile.touch')}` : ''})</p>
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
      <p class="hint muted">{t(inAppWindow ? 'settings.profile.hint_app' : 'settings.profile.hint')}</p>
    </div>
  </Panel>

  <Panel title={t('settings.device.title')}>
    <div class="scroll">
      <div class="cols">
        <label>{t('settings.language')}
          <select value={i18n.locale.id} onchange={(e) => i18n.set(e.currentTarget.value)}>
            {#each LOCALES as l (l.id)}<option value={l.id}>{l.name}</option>{/each}
          </select>
        </label>
        <label>{t('settings.rail')}
          <select value={rail.setting} onchange={(e) => rail.set(e.currentTarget.value as RailSetting)}>
            {#each RAIL_SETTINGS as r (r)}<option value={r}>{t(`settings.rail.${r}`)}</option>{/each}
          </select>
        </label>
      </div>
      <p class="hint muted">{t('settings.language.hint')}</p>
      <p class="hint muted">{t('settings.rail.hint')}</p>
    </div>
  </Panel>

  <Panel title={t('settings.units.title')}>
    <div class="scroll">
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
      <p class="hint muted">{t('settings.units.hint')} <code>/ws?speed=mph&amp;temperature=fahrenheit</code></p>
    </div>
  </Panel>

  <Panel title={t('settings.alerts.title')}>
    <div class="scroll">
      <label class="check">
        <input type="checkbox" checked={sound.enabled} onchange={(e) => sound.set(e.currentTarget.checked)} />
        {t('settings.alerts.sound')}
      </label>
      <div class="row">
        <button onclick={() => sound.warning()}>{t('settings.alerts.test_warning')}</button>
        <button onclick={() => sound.critical()}>{t('settings.alerts.test_alarm')}</button>
      </div>
      <p class="hint muted">{t('settings.alerts.hint')}</p>
    </div>
  </Panel>

  <Panel title={t('settings.custom.title')}>
    <div class="scroll">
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
    </div>
  </Panel>

  <Panel title={t('settings.devices.title')}>
    <div class="scroll">
      {#if info}
        {#if info.server.lan_urls.length}
          <p class="muted">{t('settings.devices.open')}</p>
          {#each info.server.lan_urls as url (url)}<code class="url">{url}{current ? `&profile=${current.id}` : ''}</code>{/each}
        {:else}
          <p class="muted">{t('settings.devices.local', { addr: `${info.server.bind}:${info.server.port}` })}</p>
        {/if}
        <p class="muted">{t('settings.devices.token')} <code class="url">{info.server.token}</code></p>
      {/if}
    </div>
  </Panel>

  <Panel title={t('settings.updates.title')}>
    <div class="scroll">
      <p>{t('settings.updates.version')} <strong>{upd?.current ?? info?.version ?? ''}</strong></p>
      {#if upd}
        <label class="check">
          <input
            type="checkbox"
            checked={upd.checks_enabled}
            onchange={(e) => run(() => updates.setChecks(e.currentTarget.checked), t('settings.msg.saved'))}
          />
          {t('settings.updates.auto')}
        </label>
        {#if updState}<p class={['msg', { error: updState.error }]}>{updState.text}</p>{/if}
        <div class="row">
          <button onclick={() => updates.check()} disabled={updates.busy}>{t('settings.updates.check')}</button>
          {#if upd.latest && upd.state.kind === 'available'}
            <a class="button" href={upd.release_url} target="_blank" rel="noopener noreferrer">{t('update.notes')}</a>
          {/if}
        </div>
      {/if}
      <p class="hint muted">{t('settings.updates.privacy')}</p>
    </div>
  </Panel>

  <Panel title={t('settings.about.title')}>
    <div class="scroll">
      <p><strong>RustyMFD {info?.version ?? ''}</strong> · {t('settings.about.license')}</p>
      <p>{t('settings.about.independent')}</p>
      <p class="muted">{t('settings.about.privacy')}</p>
      <p class="hint muted">{t('settings.about.trademarks')}</p>
    </div>
  </Panel>
</div>

<style>
  .scroll { overflow-y: auto; display: flex; flex-direction: column; gap: calc(var(--u) * 1.4); min-height: 0; flex: 1; overscroll-behavior: contain; }
  p { margin: 0; font-size: var(--fs-s); }
  label { display: flex; flex-direction: column; gap: calc(var(--u) * 0.5); font-size: var(--fs-xs); color: var(--muted); letter-spacing: 0.05em; }
  label.check { flex-direction: row; align-items: center; gap: var(--u); font-size: var(--fs-s); }
  input:not([type='checkbox']), select {
    min-height: calc(var(--hit) * 0.85);
    padding: 0 var(--u);
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.7);
    font-size: var(--fs-m);
    color: var(--text);
    user-select: text;
    -webkit-user-select: text;
  }
  input[type='checkbox'] { width: 1.3em; height: 1.3em; accent-color: var(--accent); }
  input:focus, select:focus { outline: 1px solid var(--accent); }
  .row { display: flex; gap: var(--u); flex-wrap: wrap; }
  button, a.button {
    display: inline-flex;
    align-items: center;
    color: var(--text);
    text-decoration: none;
    min-height: calc(var(--hit) * 0.85);
    padding: 0 calc(var(--u) * 2.4);
    background: var(--track);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    cursor: pointer;
  }
  button.primary { background: var(--accent); border-color: var(--accent); color: var(--bg); font-weight: 700; }
  button:disabled { opacity: 0.5; cursor: default; }
  .msg { color: var(--ok); }
  .msg.error { color: var(--danger); }
  .status.connected b { color: var(--ok); }
  .status.auth_failed b, .status.offline b { color: var(--danger); }
  .hint { font-size: var(--fs-xs); }
  code { font-family: ui-monospace, 'Cascadia Mono', monospace; font-size: var(--fs-xs); }
  .url { display: block; padding: calc(var(--u) * 0.6) var(--u); background: var(--bg); border: 1px solid var(--line); border-radius: calc(var(--radius) * 0.6); word-break: break-all; user-select: all; -webkit-user-select: all; color: var(--text); }
</style>
