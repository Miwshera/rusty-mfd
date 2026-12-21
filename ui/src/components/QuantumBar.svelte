<script lang="ts">
  // Quantum travel, as the game sends it: spool and calibration while aligning (no destination
  // yet), then progress, ETA and distance while traveling, and a fresh spool-up in cooldown.
  import { telemetry } from '../lib/telemetry.svelte';
  import { clamp01, percent } from '../lib/format';
  import { t } from '../lib/i18n/index.svelte';

  let { compact = false }: { compact?: boolean } = $props();

  const q = $derived(telemetry.snap?.data.quantum);
  const phase = $derived(q?.phase ?? null);
  const progress = $derived(clamp01(q?.progress));
  const alignStep = $derived.by(() => {
    if (!q) return '';
    if (q.spool < 1) return 'spooling';
    if (q.calibration <= 0) return 'spooled';
    if (q.calibration < 1) return 'calibrating';
    return 'ready';
  });
</script>

<div class={['qt', `phase-${phase ?? 'idle'}`, { compact }]}>
  {#if !q}
    <div class="idle">{t('quantum.no_drive')}</div>
  {:else if phase === 'traveling'}
    <div class="row top">
      <span class="dest">{q.destination ?? t('quantum.travel')}</span>
      <span class="eta">{telemetry.text('qt_eta')}</span>
    </div>
    <div class="track big"><div class="fill" style:width="{progress * 100}%"></div></div>
    <div class="row bottom">
      <span>{percent(q.progress)}</span>
      <span>{t('quantum.left', { distance: telemetry.text('qt_dist') })}</span>
    </div>
  {:else if phase === 'aligning'}
    <div class="row top">
      <span class="dest">{q.destination ?? t('quantum.navigation')}</span>
      <span class={['tag', { ready: alignStep === 'ready' }]}>{alignStep && t(`quantum.step.${alignStep}`)}</span>
    </div>
    <div class="pair">
      <div>
        <span class="lbl">{t('quantum.spool', { pct: percent(q.spool) })}</span>
        <div class="track"><div class="fill" style:width="{clamp01(q.spool) * 100}%"></div></div>
      </div>
      <div>
        <span class="lbl">{t('quantum.calibration', { pct: percent(q.calibration) })}</span>
        <div class="track"><div class="fill cal" style:width="{clamp01(q.calibration) * 100}%"></div></div>
      </div>
    </div>
  {:else if phase === 'cooldown'}
    <!-- The game sends no cooldown progress; the drive's spool-up is the closest it reports. -->
    <div class="row top">
      <span class="dest">{t('quantum.cooldown')}</span>
      <span class="tag">{Math.floor(q.phase_s ?? 0)} s</span>
    </div>
    <div class={{ pair: q.calibration > 0 }}>
      <div>
        <span class="lbl">{t('quantum.drive_spool', { pct: percent(q.spool) })}</span>
        <div class="track"><div class="fill cool" style:width="{clamp01(q.spool) * 100}%"></div></div>
      </div>
      {#if q.calibration > 0}
        <div>
          <span class="lbl">{t('quantum.calibration', { pct: percent(q.calibration) })}</span>
          <div class="track"><div class="fill cal" style:width="{clamp01(q.calibration) * 100}%"></div></div>
        </div>
      {/if}
    </div>
  {:else}
    <div class="row top">
      <span class="idle">{t(q.state === 'OFF' ? 'quantum.off' : 'quantum.ready')}</span>
      <span class="fuel">{t('quantum.fuel', { fuel: telemetry.text('qt_fuel') })}</span>
    </div>
  {/if}
</div>

<style>
  .qt { display: flex; flex-direction: column; gap: var(--u); justify-content: center; flex: 1; min-width: 0; }
  .qt.compact { flex: none; }
  .row { display: flex; justify-content: space-between; align-items: baseline; gap: calc(var(--u) * 2); }
  .dest { font-size: var(--fs-xl); font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .compact .dest { font-size: var(--fs-l); }
  .eta { font-size: var(--fs-xxl); font-weight: 700; color: var(--accent); font-variant-numeric: tabular-nums; }
  .compact .eta { font-size: var(--fs-xl); }
  .bottom { font-size: var(--fs-m); color: var(--muted); font-variant-numeric: tabular-nums; }
  .tag { font-size: var(--fs-s); letter-spacing: 0.15em; color: var(--accent); }
  .tag.ready { color: var(--ok); animation: blink 1s steps(2) infinite; }
  .idle, .fuel { color: var(--muted); font-size: var(--fs-m); }
  .lbl { font-size: var(--fs-xs); color: var(--muted); letter-spacing: 0.08em; }
  .pair { display: grid; grid-template-columns: 1fr 1fr; gap: calc(var(--u) * 2); }
  .track { height: var(--bar); background: var(--track); border-radius: calc(var(--bar) / 2); overflow: hidden; }
  .track.big { height: calc(var(--bar) * 3); border-radius: var(--radius); }
  .fill {
    height: 100%;
    background: linear-gradient(90deg, color-mix(in srgb, var(--accent) 60%, transparent), var(--accent));
    transition: width 120ms linear;
  }
  .fill.cal { background: var(--info); }
  .fill.cool { background: var(--info); opacity: 0.6; }
  .phase-traveling .track.big .fill { box-shadow: 0 0 calc(var(--u) * 2) var(--accent); }
</style>
