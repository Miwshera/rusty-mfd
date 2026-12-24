<script lang="ts">
  // Quantum travel, as the game sends it: spool and calibration while aligning (no destination
  // yet), then progress, ETA and distance while traveling, and a fresh spool-up in cooldown.
  // One box that keeps its place on the screen in every phase, so it is found at a glance.
  import { telemetry } from '../lib/telemetry.svelte';
  import Meter from './Meter.svelte';
  import { clamp01, percent } from '../lib/format';
  import { fieldLabel, t } from '../lib/i18n/index.svelte';

  // `compact`: every phase in two rows of the same height, for high bars.
  let { compact = false }: { compact?: boolean } = $props();

  const q = $derived(telemetry.snap?.data.quantum);
  const phase = $derived(q?.phase ?? null);
  const progress = $derived(clamp01(q?.progress));
  // 0 spooling, 1 calibrating, 2 ready: the step reached while aligning.
  const step = $derived.by(() => {
    if (!q) return -1;
    if (phase === 'traveling') return 3;
    if (q.spool < 1) return 0;
    if (q.calibration < 1) return 1;
    return 2;
  });
  const STEPS = ['quantum.step.spooling', 'quantum.step.calibrating', 'quantum.step.ready'] as const;
  const label = (id: string) => fieldLabel(telemetry.def(id), id);
</script>

<div class={['qt', `phase-${phase ?? 'idle'}`, { compact }]}>
  {#if !q}
    <div class="row"><span class="state dim">{t('quantum.no_drive')}</span></div>
  {:else if phase === 'traveling' || phase === 'aligning'}
    <div class="row">
      <span class="steps">
        {#each STEPS as key, i (key)}
          {#if i > 0}<span class="arrow">→</span>{/if}
          <span class={['step', { done: step > i, now: step === i, ready: i === 2 && step >= 2 }]}>{t(key)}</span>
        {/each}
      </span>
      {#if compact && q.destination}<span class="dest">{q.destination}</span>{/if}
      {#if compact && phase === 'traveling'}<span class="dist">{t('quantum.left', { distance: telemetry.text('qt_dist') })}</span>{/if}
      {#if phase === 'traveling'}
        <span class="big"><small>{label('qt_eta')}</small>{telemetry.text('qt_eta')}</span>
      {/if}
    </div>
    {#if phase === 'traveling'}
      <div class="track"><div class="fill" style:width="{progress * 100}%"></div></div>
      {#if !compact}
        <div class="row foot">
          <span class="dest">{q.destination ?? t('quantum.travel')}</span>
          <span class="info">{t('quantum.left', { distance: telemetry.text('qt_dist') })}</span>
        </div>
      {/if}
    {:else}
      <div class="pair">
        <div>
          <span class="lbl">{t('quantum.spool', { pct: percent(q.spool) })}</span>
          <div class="track"><div class="fill" style:width="{clamp01(q.spool) * 100}%"></div></div>
        </div>
        <div>
          <span class="lbl">{t('quantum.calibration', { pct: percent(q.calibration) })}</span>
          <div class="track"><div class="fill" style:width="{clamp01(q.calibration) * 100}%"></div></div>
        </div>
      </div>
      {#if q.destination && !compact}<div class="row foot"><span class="dest">{q.destination}</span></div>{/if}
    {/if}
  {:else if phase === 'cooldown'}
    <!-- The game sends no cooldown progress; the drive's spool-up is the closest it reports. -->
    <div class="row">
      <span class="state">{t('quantum.cooldown')}</span>
      <span class="info">{Math.floor(q.phase_s ?? 0)} s</span>
    </div>
    <div>
      <span class="lbl">{t('quantum.drive_spool', { pct: percent(q.spool) })}</span>
      <div class="track"><div class="fill cool" style:width="{clamp01(q.spool) * 100}%"></div></div>
    </div>
  {:else}
    <div class="row">
      <span class={['state', { dim: q.state === 'OFF' }]}>
        <span class="dot"></span>{t(q.state === 'OFF' ? 'quantum.off' : 'quantum.ready')}
      </span>
      {#if compact}<div class="qfuel"><Meter id="qt_fuel" tone="info" /></div>
      {:else}<span class="big"><small>{label('qt_fuel')}</small>{telemetry.text('qt_fuel')}</span>{/if}
    </div>
  {/if}
</div>

<style>
  .qt {
    display: flex;
    flex-direction: column;
    gap: var(--u);
    min-width: 0;
    padding: calc(var(--u) * 1.4) calc(var(--u) * 2);
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.6);
    background: var(--raised);
  }
  .phase-traveling, .phase-aligning { border-color: color-mix(in srgb, var(--info) 70%, var(--line)); }
  .row { display: flex; justify-content: space-between; align-items: center; gap: calc(var(--u) * 2); min-width: 0; }
  .state { display: flex; align-items: center; gap: 0.5em; font-size: var(--fs-m); font-weight: 500; white-space: nowrap; }
  .dot { width: 0.55em; height: 0.55em; border-radius: 50%; background: var(--info); flex: none; }
  .dim { color: var(--muted); }
  .dim .dot { background: var(--dim); }
  .big {
    display: flex;
    align-items: baseline;
    gap: 0.5em;
    font-family: var(--font-display);
    font-size: var(--fs-xl);
    font-weight: 600;
    line-height: 1;
    color: var(--info);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .big small { font-size: var(--fs-s); color: var(--muted); letter-spacing: 0.06em; }
  .steps { display: flex; align-items: center; gap: 0.5em; font-family: var(--font-display); font-size: var(--fs-s); font-weight: 600; letter-spacing: 0.08em; white-space: nowrap; overflow: hidden; }
  .step { color: var(--dim); }
  .step.done { color: var(--info); }
  .step.now { color: var(--info); animation: blink 1s steps(2) infinite; }
  .step.ready { color: var(--ok); animation: none; }
  .arrow { color: var(--dim); }
  .foot { font-size: var(--fs-m); }
  .dest { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; min-width: 0; }
  .info { color: var(--info); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .lbl { font-family: var(--font-display); font-size: var(--fs-s); font-weight: 600; color: var(--muted); letter-spacing: 0.06em; }
  .pair { display: grid; grid-template-columns: 1fr 1fr; gap: calc(var(--u) * 2); }
  .track { height: var(--bar); background: var(--track); border-radius: calc(var(--bar) / 2); overflow: hidden; }
  .fill { height: 100%; background: var(--info); border-radius: inherit; transition: width 120ms linear; }
  .fill.cool { opacity: 0.6; }
  .compact { height: calc(var(--fs) * 4.2); justify-content: center; padding-block: 0; }
  .compact .big { font-size: var(--fs-l); }
  .compact .dest { margin-left: auto; font-weight: 600; }
  .compact .dist { color: var(--muted); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .compact .pair > div { display: flex; align-items: center; gap: var(--u); }
  .compact .pair .track { flex: 1; }
  .qfuel { flex: 0 0 45%; }
  .phase-traveling .fill { box-shadow: 0 0 calc(var(--u) * 1.5) var(--info); }
  /* Tablets: the column is narrow, so while traveling the steps give way to the destination. */
  :global([data-tablet='true']) .compact { height: calc(var(--px) * 54); padding-inline: calc(var(--px) * 10); }
  :global([data-tablet='true']) .phase-traveling .steps { display: none; }
  :global([data-tablet='true']) .phase-traveling .dest { margin-left: 0; }
  :global([data-tablet='true']) .phase-traveling .dist { flex: 1; }
  :global([data-tablet='true']) .steps { letter-spacing: 0; gap: 0.35em; }
  :global([data-tablet='true']) .fill { box-shadow: none; }
  :global([data-tablet='true']) .state { flex: 1; min-width: 0; white-space: normal; line-height: 1.1; }
  :global([data-tablet='true']) .phase-idle .row { gap: calc(var(--px) * 8); }
  :global([data-tablet='true']) .qfuel { flex: 0 0 42%; }
</style>
