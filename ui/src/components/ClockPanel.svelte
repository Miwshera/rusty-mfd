<script lang="ts">
  // Time and date of this device: the time as the device writes it (12 or 24 hours), the date
  // in the language of the UI.
  import Panel from './Panel.svelte';
  import { clockTime } from '../lib/format';
  import { i18n, t } from '../lib/i18n/index.svelte';

  let now = $state(new Date());
  $effect(() => {
    const timer = setInterval(() => (now = new Date()), 1000);
    return () => clearInterval(timer);
  });

  const time = $derived(clockTime(now));
  const weekday = $derived(new Intl.DateTimeFormat(i18n.locale.id, { weekday: 'long' }).format(now));
  const date = $derived(new Intl.DateTimeFormat(i18n.locale.id, { day: 'numeric', month: 'long', year: 'numeric' }).format(now));
</script>

<Panel title={t('standby.time')} stretch center>
  <div class="box">
    <div class="clock">
      <div class="time">{time}</div>
      <div class="date">
        <div class="weekday">{weekday}</div>
        <div class="day">{date}</div>
      </div>
    </div>
  </div>
</Panel>

<style>
  .box { container-type: inline-size; }
  .clock { display: flex; flex-wrap: wrap; align-items: flex-end; justify-content: space-between; gap: calc(var(--u) * 1.5); }
  .time { font-family: var(--font-display); font-size: min(calc(var(--fs) * 6), 30cqi); font-weight: 700; line-height: 0.9; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .date { text-align: right; }
  :global([data-layout='bar']) .clock { flex-direction: column; align-items: flex-start; }
  :global([data-layout='bar']) .date { text-align: left; }
  .weekday { font-family: var(--font-display); font-size: calc(var(--fs) * 1.7); font-weight: 600; line-height: 1.1; text-transform: uppercase; color: var(--accent-text); }
  .day { font-size: calc(var(--fs) * 1.1); color: var(--muted); }
  :global([data-hand='true']) .time { font-size: 64px; font-weight: 600; }
  :global([data-hand='true']) .weekday { font-size: 22px; }
  :global([data-tall='true']) .weekday { font-size: calc(var(--fs) * 2); }
  :global([data-tall='true']) .day { font-size: calc(var(--fs) * 1.4); }
</style>
