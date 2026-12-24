<script lang="ts">
  // Where the player is, in one line, with the shield of the armistice zone.
  import { arenaMode, shortAmount } from '../../lib/format';
  import { fieldLabel, lastSeen, t } from '../../lib/i18n/index.svelte';
  import { display } from '../../lib/profile.svelte';
  import type { ScreenId } from '../../lib/nav.svelte';
  import { telemetry } from '../../lib/telemetry.svelte';

  let { screen }: { screen: ScreenId } = $props();

  const actor = $derived(telemetry.snap?.data.actor);
  const path = $derived(actor?.location ?? []);
  const last = $derived(actor?.last_place);
  const cs = $derived(telemetry.field('crime_stat'));
  const arena = $derived(path.length ? null : arenaMode(telemetry.snap));
  const pressure = $derived(telemetry.field('pressure')?.value);
  const vacuum = $derived(pressure !== undefined && pressure < 1);
  const balance = $derived(telemetry.field('uec')?.value);
  const uec = $derived(balance === undefined ? '' : shortAmount(balance));
  const game = $derived(screen !== 'offline' && screen !== 'menu');
</script>

<header class={{ two: game && last }}>
  {#if !game}
    <span class="standby">{screen === 'offline' ? t('context.standby') : ''}</span>
    <span class="small">RustyMFD</span>
  {:else}
    {#if last && path.length}
      <div class="stack">
        <span class="small"><span class="from">{path[0]} ·&nbsp;</span>{lastSeen(last.age_s)}</span>
        <span class="place">{last.name}</span>
      </div>
    {:else if path.length}
      <div class="line">
        {#if path.length > 1}<span class="small parent">{path[path.length - 2]}</span>{/if}
        <span class="place">{path[path.length - 1]}</span>
      </div>
    {:else}
      <span class="small">{arena ?? t('location.unknown')}</span>
    {/if}
    {#if display.wide && screen === 'eva'}
      <div class="eva">
        {#if vacuum}<span class="tag info">{t('head.vacuum')}</span>{/if}
        <span class="small">{fieldLabel(telemetry.def('ambient_radiation'), 'ambient_radiation')} <b>{telemetry.text('ambient_radiation')}</b></span>
        {#if uec}<span class="small">{t('location.balance')} <b>{uec}</b></span>{/if}
      </div>
    {/if}
    <div class="law">
      {#if cs?.value}<span class="cs">CS {cs.text}</span>{/if}
      {#if path.length && actor}
        {const label = $derived(t(actor.armistice_zone ? 'location.armistice' : 'location.no_armistice'))}
        <svg class={{ safe: actor.armistice_zone }} viewBox="0 0 24 24" role="img" aria-label={label}>
          <title>{label}</title>
          <path d="M12 2.5 4.5 5.5v6c0 4.6 3.1 8.6 7.5 10 4.4-1.4 7.5-5.4 7.5-10v-6L12 2.5z" />
          <path d={actor.armistice_zone ? 'm8.5 12 2.5 2.5 4.5-5' : 'M12 8v5M12 16v.5'} />
        </svg>
      {/if}
    </div>
  {/if}
</header>

<style>
  header {
    flex: none;
    min-height: 40px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 0 12px;
    background: var(--panel);
    border-bottom: 1px solid var(--line);
  }
  .two { min-height: 48px; }
  .line { display: flex; align-items: baseline; gap: 8px; min-width: 0; }
  .stack { display: flex; flex-direction: column; min-width: 0; line-height: 1.2; }
  span { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .small { font-size: 14px; color: var(--muted); }
  /* The place matters: what is around it gives way first. */
  .parent { flex: 0 1000 auto; min-width: 0; }
  .place { font-size: 18px; font-weight: 600; line-height: 1.25; }
  .law { flex: none; display: flex; align-items: center; gap: 8px; }
  svg { width: 22px; height: 22px; fill: none; stroke: var(--accent); stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .safe { stroke: var(--ok); }
  .cs { padding: 2px 7px; border-radius: 6px; font-family: var(--font-display); font-size: 15px; font-weight: 600; color: #fff; background: var(--crit); }
  .standby { font-family: var(--font-display); font-weight: 600; letter-spacing: 0.04em; text-transform: uppercase; color: var(--accent); }
  .eva { margin-left: auto; display: flex; align-items: center; gap: 14px; }
  .eva .small { font-family: var(--font-display); font-weight: 600; text-transform: uppercase; }
  .eva b { font-family: var(--font-display); font-size: 20px; font-weight: 600; color: var(--text); }
  /* On its side the line keeps one height, so the values below it stay where they are. */
  :global([data-wide='true']) header { height: 46px; min-height: 46px; }
  :global([data-wide='true']) .two .place { font-size: 16px; }
  /* The smallest phones: the name may take two lines, the system stands on the second page. */
  @container (max-width: 250px) {
    .from { display: none; }
    :global([data-wide='true']) .two { padding: 0 8px; }
    :global([data-wide='true']) .two .place { font-size: 14px; line-height: 1.05; white-space: normal; }
    :global([data-wide='true']) .two .small { line-height: 1.05; }
  }
</style>
