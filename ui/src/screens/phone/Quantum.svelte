<script lang="ts">
  // The quantum jump, in the place of hull and fuel: spool and calibration, then destination and
  // time, then the cooldown.
  import { clamp01, percent } from '../../lib/format';
  import { fieldLabel, t } from '../../lib/i18n/index.svelte';
  import { telemetry } from '../../lib/telemetry.svelte';

  const q = $derived(telemetry.snap?.data.quantum);
</script>

{#snippet bar(label: string, text: string, v: number | undefined)}
  <div class="bar">
    <div class="p-row"><span class="label">{label}</span><span class="v">{text}</span></div>
    <div class="track"><div class="fill" style:width="{clamp01(v) * 100}%"></div></div>
  </div>
{/snippet}

{#if q?.phase === 'traveling'}
  <div>
    <div class="dest">{q.destination ?? t('quantum.travel')}</div>
    <div class="p-note">{t('quantum.left', { distance: telemetry.text('qt_dist') })}</div>
  </div>
  {@render bar(fieldLabel(telemetry.def('qt_eta'), 'qt_eta'), telemetry.text('qt_eta'), q.progress)}
{:else if q?.phase === 'aligning'}
  {@render bar(t('quantum.step.spooling'), percent(q.spool), q.spool)}
  {@render bar(t('quantum.step.calibrating'), percent(q.calibration), q.calibration)}
{:else if q}
  <div class="cooling">{@render bar(`${t('quantum.cooldown')} · ${t('quantum.spool')}`, percent(q.spool), q.spool)}</div>
{/if}

<style>
  .dest { font-size: 18px; font-weight: 600; line-height: 1.2; }
  .bar { display: flex; flex-direction: column; gap: 4px; }
  .label { font-family: var(--font-display); font-size: 14px; font-weight: 600; letter-spacing: 0.03em; color: var(--muted); }
  .cooling .label { color: var(--info); animation: blink 1s steps(2) infinite; }
  .v { font-family: var(--font-display); font-size: var(--value, 28px); font-weight: 600; line-height: 1; font-variant-numeric: tabular-nums; white-space: nowrap; color: var(--info); }
  .track { height: 6px; border-radius: 3px; background: var(--bg); overflow: hidden; }
  .fill { height: 100%; border-radius: inherit; background: var(--info); transition: width 120ms linear; }
</style>
