<script lang="ts">
  // Main menu, loading, and in game without a character yet: one calm full screen with the
  // state in the middle; panels would only show empty boxes here. Once the game is loaded, it
  // fades out over the first screen of the session.
  import { fade } from 'svelte/transition';
  import { telemetry } from '../lib/telemetry.svelte';
  import { t } from '../lib/i18n/index.svelte';

  const kind = $derived(telemetry.snap?.context.kind);
  const target = $derived(telemetry.snap?.sub.loading);
  const loading = $derived(kind === 'loading');
  const title = $derived(
    loading
      ? t(target ? `menu.loading.${target}` : 'menu.loading')
      : t(kind === 'menu' ? 'menu.main' : 'menu.in_game'),
  );
</script>

<div class="splash" out:fade|global={{ duration: 500 }}>
  <div class="title">{title}</div>
  <div class={['progress', { hidden: !loading }]} aria-hidden="true"><span></span></div>
</div>

<style>
  /* Opaque and on top, so the screen below appears as this one fades. */
  .splash {
    position: relative;
    z-index: 1;
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: calc(var(--u) * 3);
    background: var(--bg);
    text-align: center;
  }
  .title {
    font-family: var(--font-display);
    font-size: var(--fs-xxl);
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--text);
  }
  /* An indeterminate bar: the game reports no progress. */
  .progress {
    position: relative;
    width: min(calc(var(--fs) * 22), 60%);
    height: calc(var(--u) * 0.6);
    background: var(--track);
    border-radius: var(--u);
    overflow: hidden;
  }
  .progress span {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 30%;
    background: var(--accent);
    border-radius: inherit;
    animation: sweep 1.6s ease-in-out infinite;
  }
  .hidden { visibility: hidden; }
  @keyframes sweep {
    from { left: -30%; }
    to { left: 100%; }
  }
  @media (prefers-reduced-motion: reduce) {
    .progress span { animation: none; left: 0; width: 100%; opacity: 0.5; }
  }
</style>
