<script lang="ts">
  // Alerts from the server (see mfd-core alerts.rs), above every screen. A warning chimes once
  // when it appears; a critical alert repeats until it clears or is muted.
  import { telemetry } from '../lib/telemetry.svelte';
  import { sound } from '../lib/sound.svelte';
  import { has, t } from '../lib/i18n/index.svelte';
  import type { Alert } from '../lib/types';

  const alerts = $derived(telemetry.link === 'open' ? (telemetry.snap?.alerts ?? []) : []);
  let muted = $state<Set<string>>(new Set());
  let heard = new Set<string>();

  // Forget mutes and chimes of alerts that cleared, so they sound again next time.
  $effect(() => {
    const now = new Set(alerts.map((a) => a.id));
    heard = new Set([...heard].filter((id) => now.has(id)));
    if ([...muted].some((id) => !now.has(id))) muted = new Set([...muted].filter((id) => now.has(id)));
    for (const a of alerts) {
      if (heard.has(a.id) || muted.has(a.id)) continue;
      heard.add(a.id);
      if (a.level === 'critical') sound.critical();
      else sound.warning();
    }
  });

  const critical = $derived(alerts.some((a) => a.level === 'critical' && !muted.has(a.id)));
  $effect(() => {
    if (!critical) return;
    const timer = setInterval(() => sound.critical(), 2000);
    return () => clearInterval(timer);
  });

  const mute = (id: string) => (muted = new Set([...muted, id]));
  // The server's English texts are the fallback for alerts this UI has no translation for.
  const text = (a: Alert, part: 'title' | 'detail') => {
    const key = `alert.${a.id}.${part}`;
    return has(key) ? t(key, a.params) : a[part];
  };
</script>

{#if alerts.length}
  <div class="alerts" role="alert">
    {#each alerts as a (a.id)}
      <div class={['alert', a.level, { muted: muted.has(a.id) }]}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3L2 21h20L12 3zM12 10v5M12 18v.5" /></svg>
        <div class="text">
          <strong>{text(a, 'title')}</strong>
          <span>{text(a, 'detail')}</span>
        </div>
        {#if sound.enabled && !muted.has(a.id)}
          <button onclick={() => mute(a.id)} title={t('alert.mute.hint')}>{t('alert.mute')}</button>
        {/if}
      </div>
    {/each}
  </div>
{/if}

<style>
  /* Its own row above the screen (see App.svelte): the panels move down instead of hiding. */
  .alerts {
    grid-area: 1 / 1;
    margin-bottom: var(--gap);
    display: flex;
    flex-direction: column;
    gap: var(--u);
  }
  .alert {
    display: flex;
    align-items: center;
    gap: calc(var(--u) * 2);
    padding: calc(var(--u) * 1.5) calc(var(--u) * 2.5);
    border-radius: var(--radius);
    border: 2px solid var(--c);
    background: color-mix(in srgb, var(--c) 22%, #05070a);
    box-shadow: 0 0 calc(var(--u) * 4) color-mix(in srgb, var(--c) 45%, transparent);
  }
  :global([data-tall='true']) .alert { padding-block: calc(var(--u) * 0.5); }
  :global([data-tall='true']) strong { font-size: var(--fs-l); }
  :global([data-tall='true']) .text span { font-size: var(--fs-m); }
  .warning { --c: var(--warn); }
  .critical { --c: var(--crit); animation: flash 0.8s steps(2) infinite; }
  .critical.muted { animation: none; }
  svg { width: calc(var(--fs) * 2.2); flex: none; fill: none; stroke: var(--c); stroke-width: 2; stroke-linejoin: round; stroke-linecap: round; }
  .text { flex: 1; display: flex; align-items: baseline; flex-wrap: wrap; column-gap: calc(var(--u) * 2.5); min-width: 0; }
  strong {
    font-family: var(--font-display);
    font-size: var(--fs-xl);
    font-weight: 700;
    color: var(--c);
    text-transform: uppercase;
    letter-spacing: 0.06em;
    white-space: nowrap;
  }
  span { font-size: var(--fs-l); }
  button {
    min-height: var(--hit);
    padding: 0 calc(var(--u) * 2);
    border: 1px solid var(--c);
    border-radius: var(--radius);
    background: transparent;
    color: var(--c);
    font-family: var(--font-display);
    font-size: var(--fs-m);
    font-weight: 700;
    letter-spacing: 0.1em;
    cursor: pointer;
  }
  @keyframes flash { 50% { background: color-mix(in srgb, var(--c) 40%, #05070a 60%); } }
</style>
