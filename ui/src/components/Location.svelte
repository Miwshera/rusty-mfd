<script lang="ts">
  // Where the player is, and whether that is an armistice zone: the zone badge is meant to be
  // read at a glance, so inside and outside look clearly different (filled green / amber outline).
  import { telemetry } from '../lib/telemetry.svelte';
  import { lastSeen, t } from '../lib/i18n/index.svelte';
  import { arenaMode } from '../lib/format';

  // `inline`: path left, zone and jurisdiction right, in one row. `big`: a large path, for a panel
  // of its own. `jurisdiction`: false when the panel shows it elsewhere (in its head).
  let {
    inline = false,
    big = false,
    jurisdiction = true,
  }: { inline?: boolean; big?: boolean; jurisdiction?: boolean } = $props();

  const actor = $derived(telemetry.snap?.data.actor);
  const known = $derived(!!actor && actor.location.length > 0);
  const cs = $derived(telemetry.field('crime_stat'));
  // Aboard a ship the game only names the system; the last exact place says more.
  const last = $derived(actor?.last_place);
  // Arena Commander and Star Marine have no location: their mode says where you are.
  const arena = $derived(known ? null : arenaMode(telemetry.snap));
</script>

<div class={['loc', { inline, big }]}>
  {#if known && actor && last}
    <div class="path remembered">
      <span class="since">{actor.location[0]} · {lastSeen(last.age_s)}</span>
      <span class="last">{last.name}</span>
    </div>
  {:else if known && actor}
    <div class="path">
      {#each actor.location as name, i (i)}
        {#if i > 0}<span class="sep">›</span>{/if}<span class={{ last: i === actor.location.length - 1 }}>{name}</span>
      {/each}
    </div>
  {:else if arena}
    <div class="path"><span class="last">{arena}</span></div>
  {:else}
    <div class="path dim">{t('location.unknown')}</div>
  {/if}
  <div class="law">
    {#if known && actor}
      <span class={['zone', actor.armistice_zone ? 'safe' : 'open']}>
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path d="M12 2.5 4.5 5.5v6c0 4.6 3.1 8.6 7.5 10 4.4-1.4 7.5-5.4 7.5-10v-6L12 2.5z" />
          {#if actor.armistice_zone}<path class="mark" d="m8.5 12 2.5 2.5 4.5-5" />
          {:else}<path class="mark" d="M12 8v5M12 16v.5" />{/if}
        </svg>
        {t(actor.armistice_zone ? 'location.armistice' : 'location.no_armistice')}
      </span>
    {/if}
    {#if jurisdiction && actor?.jurisdiction}<span class="chip">{actor.jurisdiction}</span>{/if}
    {#if cs?.value}<span class="chip crit">CS {cs.text}</span>{/if}
  </div>
</div>

<style>
  .loc { display: flex; flex-direction: column; gap: var(--u); min-width: 0; }
  .loc.inline { flex-direction: row; align-items: center; justify-content: space-between; flex-wrap: wrap; }
  .path { font-size: var(--fs-m); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; color: var(--muted); min-width: 0; }
  .last { color: var(--text); font-weight: 600; }
  /* Where you are is what counts: larger than the places around it. */
  .inline .path { font-size: calc(var(--fs) * 1.1); line-height: 1.2; }
  .inline .last { font-size: var(--fs-l); }
  .big { gap: calc(var(--u) * 1.5); }
  /* Large, so it may wrap: the last part (where you are) must stay readable. */
  .big .path { font-family: var(--font-display); font-size: var(--fs-xl); font-weight: 600; line-height: 1.1; display: flex; flex-wrap: wrap; align-items: baseline; }
  /* Two lines: the system and the age small, below them the place. */
  .path.remembered { display: flex; flex-direction: column; flex-wrap: nowrap; align-items: stretch; }
  .remembered span { overflow: hidden; text-overflow: ellipsis; }
  .since { font-family: var(--font-body); font-size: var(--fs-s); font-weight: 400; line-height: 1.2; }
  .big .remembered .last { white-space: normal; }
  .inline .remembered { flex: 1 1 0; min-width: min(100%, calc(var(--fs) * 13)); }
  .sep { margin: 0 0.35em; color: var(--dim); }
  .dim { color: var(--dim); }
  .law { display: flex; flex-wrap: wrap; align-items: center; gap: calc(var(--u) * 0.8); }
  .zone {
    display: inline-flex;
    align-items: center;
    gap: 0.4em;
    font-family: var(--font-display);
    font-size: var(--fs-l);
    font-weight: 700;
    letter-spacing: 0.08em;
    line-height: 1;
    padding: 0.25em 0.7em 0.25em 0.5em;
    border: 2px solid;
    border-radius: calc(var(--radius) * 0.6);
    white-space: nowrap;
  }
  .zone svg { width: 1.1em; height: 1.1em; fill: none; stroke: currentColor; stroke-width: 2; stroke-linejoin: round; stroke-linecap: round; }
  .safe { color: #021f0d; background: var(--ok); border-color: var(--ok); }
  .safe svg path:first-child { fill: color-mix(in srgb, #021f0d 15%, transparent); }
  .open { color: var(--accent-text); border-color: var(--accent); background: color-mix(in srgb, var(--accent) 10%, transparent); }
  /* High bars: the badge as an outline, the place on a line of its own. */
  :global(:is([data-tall='true'], [data-hand='true'])) .zone { font-size: var(--fs-m); font-weight: 600; padding: 0.55em 0.9em 0.55em 0.7em; border-width: 1px; }
  :global(:is([data-tall='true'], [data-hand='true'])) .safe { color: var(--ok); background: color-mix(in srgb, var(--ok) 14%, var(--panel)); }
  :global(:is([data-tall='true'], [data-hand='true'])) .safe svg path:first-child { fill: none; }
  :global(:is([data-tall='true'], [data-hand='true'])) .chip { font-size: var(--fs-m); }
  :global(:is([data-tall='true'], [data-hand='true'])) .big { gap: calc(var(--u) * 1.2); }
  :global(:is([data-tall='true'], [data-hand='true'])) .big .path { font-family: var(--font-body); font-size: var(--fs-m); font-weight: 400; }
  :global(:is([data-tall='true'], [data-hand='true'])) .big .last { flex: 0 0 auto; width: 100%; font-size: calc(var(--fs) * 1.7); font-weight: 600; overflow: hidden; text-overflow: ellipsis; }
  .chip {
    font-size: calc(var(--fs) * 1.1);
    font-weight: 500;
    padding: 0.2em 0.6em;
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.6);
    color: var(--text);
    background: var(--raised);
  }
  .crit { color: #fff; background: var(--crit); border-color: var(--crit); }
  @container slot (max-height: 155px) {
    :global([data-tall='true']) .big { gap: calc(var(--u) * 0.6); }
    :global([data-tall='true']) .zone { padding-block: 0.3em; }
  }
  :global([data-hand='true']) .zone { font-size: 14px; padding: 6px 10px 6px 8px; letter-spacing: 0.03em; }
  :global([data-hand='true']) .chip { font-size: 14px; }
  :global([data-hand='true']) .big .last { font-size: 20px; white-space: normal; }
  :global([data-tablet='true']) .loc { gap: calc(var(--px) * 6); }
  :global([data-tablet='true']) .path { font-size: var(--fs); line-height: 1.2; }
  :global([data-tablet='true']) .last { font-size: var(--fs-l); }
  :global([data-tablet='true']) .zone { padding: calc(var(--px) * 5) calc(var(--px) * 9) calc(var(--px) * 5) calc(var(--px) * 7); }
  :global([data-tablet='true']) .law { justify-content: space-between; }
  @container slot (min-height: 150px) {
    :global([data-tablet='true']) .loc:not(.inline) { gap: calc(var(--px) * 11); }
    :global([data-tablet='true']) .loc:not(.inline) .path { white-space: normal; }
    :global([data-tablet='true']) .loc:not(.inline) .last { font-size: calc(var(--fs) * 1.6); }
  }
</style>
