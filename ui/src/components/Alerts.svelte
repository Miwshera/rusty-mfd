<script lang="ts" module>
  // Kept here: on tablets the strip moves with the screen, and must not chime again then.
  let muted = $state<{ ids: Set<string> }>({ ids: new Set() });
  let heard = new Set<string>();
</script>

<script lang="ts">
  // Alerts from the server (see mfd-core alerts.rs), above every screen. A warning chimes once
  // when it appears; a critical alert repeats until it clears or is muted.
  import { telemetry } from '../lib/telemetry.svelte';
  import { sound } from '../lib/sound.svelte';
  import { has, t } from '../lib/i18n/index.svelte';
  import { display } from '../lib/profile.svelte';
  import type { Alert } from '../lib/types';

  const alerts = $derived(telemetry.link === 'open' ? (telemetry.snap?.alerts ?? []) : []);

  // Forget mutes and chimes of alerts that cleared, so they sound again next time.
  $effect(() => {
    const now = new Set(alerts.map((a) => a.id));
    heard = new Set([...heard].filter((id) => now.has(id)));
    if ([...muted.ids].some((id) => !now.has(id))) muted.ids = new Set([...muted.ids].filter((id) => now.has(id)));
    for (const a of alerts) {
      if (heard.has(a.id) || muted.ids.has(a.id)) continue;
      heard.add(a.id);
      if (a.level === 'critical') sound.critical();
      else sound.warning();
    }
  });

  const critical = $derived(alerts.some((a) => a.level === 'critical' && !muted.ids.has(a.id)));
  $effect(() => {
    if (!critical) return;
    const timer = setInterval(() => sound.critical(), 2000);
    return () => clearInterval(timer);
  });

  // Phones and tablets have room for one: the most urgent that is not silenced yet.
  const shown = $derived(display.hand ? [alerts.find((a) => !muted.ids.has(a.id)) ?? alerts[0]].filter(Boolean) : alerts);

  const mute = (id: string) => (muted.ids = new Set([...muted.ids, id]));
  // The server's English texts are the fallback for alerts this UI has no translation for.
  const text = (a: Alert, part: 'title' | 'detail') => {
    const key = `alert.${a.id}.${part}`;
    return has(key) ? t(key, a.params) : a[part];
  };
</script>

{#if shown.length}
  <div class="alerts" role="alert">
    {#each shown as a (a.id)}
      <div class={['alert', a.level, { muted: muted.ids.has(a.id) }]}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3L2 21h20L12 3zM12 10v5M12 18v.5" /></svg>
        <div class="text">
          <strong>{text(a, 'title')}</strong>
          <span>{text(a, 'detail')}</span>
        </div>
        {#if alerts.length > shown.length}<b>+{alerts.length - shown.length}</b>{/if}
        {#if sound.enabled && !muted.ids.has(a.id)}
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
  /* Phones: a filled strip in the place of the top line. */
  :global([data-hand='true']) .alerts { flex: none; margin: 0; }
  :global([data-hand='true']) .alert { min-height: 56px; gap: 10px; padding: 0 0 0 12px; border: 0; border-radius: 0; box-shadow: none; color: #0a0d12; background: var(--c); }
  :global([data-hand='true']) .critical { animation-name: strip; }
  :global([data-hand='true']) .critical.muted { animation: none; }
  :global([data-hand='true']) .text { flex-direction: column; flex-wrap: nowrap; padding: 2px 0; line-height: 1.1; }
  :global([data-hand='true']) strong { font-size: 18px; color: inherit; white-space: normal; }
  :global([data-hand='true']) .text span { font-size: 14px; font-weight: 500; }
  :global([data-hand='true']) svg { width: 24px; stroke: currentColor; }
  :global([data-hand='true']) button { align-self: stretch; min-width: 72px; padding: 0 12px; border: 0; border-radius: 0; color: var(--text); background: #0a0d12; }
  @keyframes strip { 50% { background: color-mix(in srgb, var(--c) 72%, #fff); } }
  /* Narrow phones: the words need the width, the filled strip is sign enough. */
  @media (max-width: 379px) { :global([data-hand='true']) .text { margin-left: -2px; } :global([data-hand='true']) svg { display: none; } }
  :global([data-tablet='true']) .alert { min-height: calc(var(--px) * 60); border-radius: 8px; overflow: hidden; }
  /* On its side the strip stands in the narrow column of the values. */
  :global([data-wide='true']) .alert { min-height: 60px; }
  @container (max-width: 250px) {
    :global([data-wide='true']) .alert { padding-left: 8px; }
    :global([data-wide='true']) strong { font-size: 16px; letter-spacing: 0; }
    :global([data-wide='true']) svg, :global([data-wide='true']) .text span { display: none; }
    :global([data-wide='true']) button { min-width: 62px; padding: 0 6px; }
  }
</style>
