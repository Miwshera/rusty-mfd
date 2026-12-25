<script lang="ts">
  // The weather at the place from the settings, by wttr.in. Without a place it says so and
  // leads to the settings; nothing is asked then.
  import Panel from './Panel.svelte';
  import { clockTime } from '../lib/format';
  import { ICONS } from '../lib/icons';
  import { nav } from '../lib/nav.svelte';
  import { press } from '../lib/press';
  import { display } from '../lib/profile.svelte';
  import { standby } from '../lib/standby.svelte';
  import { i18n, t } from '../lib/i18n/index.svelte';
  import type { Condition } from '../lib/types';

  const w = $derived(standby.weather);
  const r = $derived(w?.report);
  const low = $derived(display.layout === 'bar' && display.height < 600);

  // Moon instead of sun between sunset and sunrise. The report renews itself, and with it this.
  const night = $derived.by(() => {
    if (!r?.sunrise || !r.sunset) return false;
    const d = new Date();
    const now = `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`;
    return now < r.sunrise || now >= r.sunset;
  });
  const icon = (c: Condition, dark = false) =>
    ICONS[dark && c === 'clear' ? 'moon' : dark && c === 'partly_cloudy' ? 'cloudy' : c];

  const num = (n: number, digits = 0) => n.toLocaleString(i18n.locale.id, { maximumFractionDigits: digits, useGrouping: false });
  // "WSW" in the language's own letters, as on the compass.
  const direction = $derived(
    (r?.wind_dir ?? '').replace(/[NESW]/g, (c) => t(`compass.${c.toLowerCase()}` as 'compass.n')),
  );
  const facts = $derived(
    r
      ? [
          { label: t('weather.wind'), value: `${num(r.wind)} ${r.wind_unit} ${direction}` },
          { label: t('weather.humidity'), value: `${num(r.humidity)} %` },
          { label: t('weather.pressure'), value: `${num(r.pressure)} hPa` },
          { label: t('weather.precip'), value: `${num(r.precip, 1)} mm` },
        ]
      : [],
  );
  const forecast = $derived(
    r
      ? [
          { label: t('weather.today'), icon: icon(r.today.condition), value: `${num(r.today.max)}° / ${num(r.today.min)}°` },
          { label: t('weather.tonight'), icon: icon(r.tonight.condition, true), value: `${num(r.tonight.temp)}°` },
          { label: t('weather.tomorrow'), icon: icon(r.tomorrow.condition), value: `${num(r.tomorrow.max)}° / ${num(r.tomorrow.min)}°` },
        ]
      : [],
  );
  const problem = $derived(
    w?.error === 'not_found' ? t('weather.not_found', { place: w.location }) : w?.error ? t('weather.unavailable') : '',
  );
</script>

{#snippet svg(d: string)}<svg viewBox="0 0 24 24" aria-hidden="true"><path {d} /></svg>{/snippet}

<Panel title={t('weather.title')} stretch>
  {#snippet aside()}
    {#if w?.location}<span class="tag info place">{w.location}</span>{/if}
  {/snippet}
  {#if r}
    <div class={['report', { low }]}>
      <div class="now">
        <div class="icon">{@render svg(icon(r.condition, night))}</div>
        <div class="temp">
          <div class="big">{num(r.temp)}{w?.temp_unit}</div>
          <div class="muted">{t(`weather.${r.condition}`)}</div>
        </div>
        <div class="feels">
          <span class="lbl">{t('weather.feels')}</span>
          <span class="mid">{num(r.feels)}{w?.temp_unit}</span>
        </div>
      </div>
      <div class="facts">
        {#each low ? facts.slice(0, 2) : facts as f (f.label)}
          <div class="box"><span class="lbl">{f.label}</span><span class="val">{f.value}</span></div>
        {/each}
      </div>
      <div class="forecast">
        {#each forecast as f (f.label)}
          <div class="box"><span class="lbl">{f.label}</span><span class="val">{@render svg(f.icon)}{f.value}</span></div>
        {/each}
      </div>
      <div class="source">
        {#if problem}<span class="warn">{problem}</span>
        {:else if w?.updated}<span>{t('weather.updated', { time: clockTime(new Date(w.updated * 1000)) })}</span>{/if}
        <span>wttr.in</span>
      </div>
    </div>
  {:else if w}
    <div class="empty">
      <p>{!w.location ? t('weather.no_place') : problem || t('weather.loading')}</p>
      {#if !w.location || w.error === 'not_found'}
        <button class="setup" {@attach press({ onpress: () => nav.openSettings('weather') })}>{t('weather.choose')}</button>
      {/if}
    </div>
  {/if}
</Panel>

<style>
  svg { flex: none; width: 1.3em; height: 1.3em; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .place { max-width: calc(var(--fs) * 14); overflow: hidden; text-overflow: ellipsis; }
  .report { flex: 1; display: flex; flex-direction: column; gap: calc(var(--u) * 1.5); }
  /* The present in the middle of the free height, the forecast at the bottom. */
  .now { margin-top: auto; display: flex; align-items: center; gap: calc(var(--u) * 2.2); }
  .icon { display: flex; padding: calc(var(--u) * 1.2); font-size: calc(var(--fs) * 2.2); color: var(--info); background: var(--raised); border: 1px solid var(--line); border-radius: calc(var(--radius) * 0.6); }
  .low .icon { font-size: calc(var(--fs) * 1.7); }
  .temp { flex: 1; min-width: 0; }
  .big { font-family: var(--font-display); font-size: calc(var(--fs) * 3.6); font-weight: 700; line-height: 1; }
  .feels { display: flex; flex-direction: column; align-items: flex-end; }
  .mid { font-family: var(--font-display); font-size: calc(var(--fs) * 2); font-weight: 600; line-height: 1.1; }
  .facts { margin: var(--u) 0 auto; display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: calc(var(--u) * 1.2); }
  .forecast { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: calc(var(--u) * 1.2); padding-top: calc(var(--u) * 1.5); border-top: 1px solid var(--line); }
  .box { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0 var(--u); min-width: 0; padding: calc(var(--u) * 0.9) calc(var(--u) * 1.6); background: var(--raised); border: 1px solid var(--line); border-radius: calc(var(--radius) * 0.6); }
  .lbl { font-family: var(--font-display); font-size: var(--fs-xs); font-weight: 600; letter-spacing: 0.1em; text-transform: uppercase; color: var(--muted); }
  .val { display: inline-flex; align-items: center; gap: 0.4em; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .val svg { color: var(--info); }
  .source { display: flex; justify-content: space-between; gap: var(--u); font-size: var(--fs-xs); color: var(--muted); }
  .warn { color: var(--accent-text); }
  .empty { flex: 1; display: flex; flex-direction: column; align-items: flex-start; justify-content: center; gap: calc(var(--u) * 2); }
  p { margin: 0; max-width: 50ch; line-height: 1.4; color: var(--muted); }
  button { color: var(--text); background: var(--raised); border: 1px solid color-mix(in srgb, var(--muted) 45%, var(--panel)); border-radius: calc(var(--radius) * 0.6); cursor: pointer; }
  button:global([data-pressed]) { border-color: var(--accent); color: var(--accent-text); }
  .setup { min-height: var(--hit); padding: 0 calc(var(--u) * 2.6); font-family: var(--font-display); font-weight: 700; letter-spacing: 0.06em; text-transform: uppercase; }
  :global([data-phone='true']) .now { margin-top: 0; }
  :global([data-phone='true']) .facts { margin-bottom: 0; }
  :global([data-phone='true']) .box { flex-direction: column; align-items: flex-start; padding: 8px 10px; }
  :global([data-wide='true']) .facts { grid-template-columns: repeat(4, minmax(0, 1fr)); }
  :global([data-tablet='true']) .report { justify-content: space-between; }
  :global([data-tablet='true']) .now, :global([data-tablet='true']) .facts { margin: 0; }
  :global([data-tablet='true']) .big { font-size: calc(var(--fs) * 4.4); }
  :global([data-tablet='true']) .icon { font-size: calc(var(--fs) * 3); }
  :global([data-tablet='true']) .box { flex-direction: column; align-items: flex-start; gap: calc(var(--px) * 4); padding: calc(var(--px) * 11); }
  :global([data-tablet='true']) .val { font-size: calc(var(--fs) * 1.35); font-weight: 600; }
  @container slot (min-height: 600px) {
    :global([data-tablet='true']) .box { min-height: calc(var(--px) * 104); justify-content: center; }
    :global([data-tablet='true']) .val { font-size: calc(var(--fs) * 1.6); }
  }
  /* High bars: read from a distance, and there is room. */
  :global([data-tall='true']) .big { font-size: calc(var(--fs) * 5.4); }
  :global([data-tall='true']) .icon { font-size: calc(var(--fs) * 3.6); }
  :global([data-tall='true']) .temp .muted { font-size: calc(var(--fs) * 1.35); }
  :global([data-tall='true']) .mid { font-size: calc(var(--fs) * 3); }
  :global([data-tall='true']) .lbl { font-size: calc(var(--fs) * 1.05); letter-spacing: 0.06em; }
  :global([data-tall='true']) .box { min-height: calc(var(--fs) * 3.6); }
  :global([data-tall='true']) .val { font-size: calc(var(--fs) * 1.6); font-weight: 600; }
  :global([data-tall='true']) .source { font-size: var(--fs); }
  :global([data-phone='true']) .val { font-size: 18px; font-weight: 600; }
</style>
