<script lang="ts">
  // A crew station: the buttons of its mode, and the ship above them.
  import { fade, fly } from 'svelte/transition';
  import { actions } from '../../lib/actions.svelte';
  import { MODES, MODE_ACTIONS, SEATED } from '../../lib/actionlists';
  import ActionButton from '../../components/ActionButton.svelte';
  import Panel from '../../components/Panel.svelte';
  import { t, value } from '../../lib/i18n/index.svelte';
  import { nav } from '../../lib/nav.svelte';
  import { telemetry } from '../../lib/telemetry.svelte';
  import Controls from './Controls.svelte';
  import Extras from './Extras.svelte';
  import ShipValues from './ShipValues.svelte';

  const opMode = $derived(telemetry.snap?.sub.operator_mode);
  const mode = $derived(value(opMode?.replaceAll('_', ' ')) ?? t('crew.station'));
  const buttons = $derived(actions.on ? (MODE_ACTIONS[opMode ?? ''] ?? []) : []);
  const modes = $derived(MODES.filter((m) => actions.has(m.name)));
  let open = $state(false);
  // The sheet has done its work once the game changed the mode.
  $effect(() => {
    void opMode;
    open = false;
  });
</script>

{#if !nav.more}
  <div class="p-main">
    <section class="p-values" style:--min="{buttons.length > 9 ? 66 : 250}px"><ShipValues compact={buttons.length > 9} /></section>
    {#if modes.length}
      <button type="button" class="mode" aria-expanded={open} onclick={() => (open = true)}>
        {t('crew.station_mode')}: {mode}<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
      </button>
    {:else}<div class="mode show">{t('crew.station_mode')}: {mode}</div>{/if}
    <Controls items={buttons.map((action) => ({ action }))} columns={buttons.length === 4 ? 2 : 3} />
  </div>
{:else}
  <div class="p-more">
    {#if actions.on}<Panel title={t('panel.character_actions')}><Controls columns={2} items={SEATED.map((action) => ({ action }))} /></Panel>{/if}
    <Extras warnings vitals />
  </div>
{/if}

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="shade" transition:fade={{ duration: 80 }} onclick={() => (open = false)}></div>
  <div class="sheet" role="dialog" aria-label={t('crew.station_mode')} transition:fly={{ y: 200, duration: 120 }}>
    <div class="title">{t('crew.station_mode')}</div>
    <div class="modes">
      {#each modes as m (m.name)}
        <ActionButton name={m.name} label={t(m.label)} active={m.mode === opMode} toggle />
      {/each}
    </div>
  </div>
{/if}

<style>
  .mode {
    position: relative;
    min-height: 52px;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 4px 12px 10px;
    font-family: var(--font-display);
    font-size: 16px;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-transform: uppercase;
    color: var(--accent-text);
    background: var(--raised);
    border: 1px solid var(--accent);
    border-radius: 8px;
    cursor: pointer;
    touch-action: manipulation;
  }
  .mode:not(.show)::after { content: ''; position: absolute; left: 50%; bottom: 6px; width: 40px; height: 4px; border-radius: 2px; transform: translateX(-50%); background: var(--accent); }
  .show { padding-bottom: 4px; border-color: var(--line); cursor: default; }
  svg { width: 18px; height: 18px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .shade { position: fixed; inset: 0; z-index: 11; background: rgb(5 8 12 / 0.75); }
  .sheet { position: fixed; left: 0; right: 0; bottom: 0; z-index: 12; padding: 14px 12px calc(12px + env(safe-area-inset-bottom, 0px)); background: var(--panel); border-top: 1px solid var(--line); border-radius: 10px 10px 0 0; }
  .title { margin-bottom: 12px; font-family: var(--font-display); font-weight: 600; letter-spacing: 0.04em; text-transform: uppercase; color: var(--muted); }
  .modes { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); grid-auto-rows: 60px; gap: 8px; }
  .modes > :global(:last-child:nth-child(odd)) { grid-column: 1 / -1; }
</style>
