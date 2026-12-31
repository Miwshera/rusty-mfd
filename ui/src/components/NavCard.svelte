<script lang="ts">
  // The middle of the navigation panel, for what the pilot needs right now: the quantum jump (where
  // to, how long, how far), the drive's spool and calibration in quantum mode, else the compass.
  // One height for all of them, so nothing around it moves.
  import { telemetry } from '../lib/telemetry.svelte';
  import { clamp01, percent } from '../lib/format';
  import { fieldLabel, t } from '../lib/i18n/index.svelte';
  import Compass from './Compass.svelte';
  import Tap from './Tap.svelte';

  /** The quantum views; without them the compass. */
  let { quantum }: { quantum: boolean } = $props();

  const q = $derived(telemetry.snap?.data.quantum);
  const phase = $derived(q?.phase);
  const spooled = $derived((q?.spool ?? 0) >= 1);
  const calibrated = $derived((q?.calibration ?? 0) >= 1);
  const ready = $derived(phase === 'aligning' && spooled && calibrated);
  // The drive needs no target to spool, but one to calibrate. Most pilots fly in quantum mode all
  // the time, so without a target nothing blinks.
  const steps = $derived([
    { key: 'quantum.step.spooling', done: spooled, now: !spooled },
    { key: 'quantum.step.calibrating', done: spooled && calibrated, now: spooled && !calibrated && (q?.calibration ?? 0) > 0 },
    { key: 'quantum.step.ready', done: ready, now: false },
  ] as const);
</script>

{#snippet bar(label: string, v: number | undefined)}
  <div class="col">
    <div class="row"><span class="label">{label}</span><span class="pct">{percent(clamp01(v))}</span></div>
    <div class="track"><div class="fill" style:width="{clamp01(v) * 100}%"></div></div>
  </div>
{/snippet}

<div class="nav-card">
  {#if quantum && q}
    <Tap name="v_toggle_qdrive_engagement" block watch={() => telemetry.snap?.sub.quantum}>
      {#if phase === 'traveling'}
        <div class="card jump">
          <div class="row">
            <span class="label from">{q.destination ? t('quantum.destination') : ''}</span>
            <span class="label">{fieldLabel(telemetry.def('qt_eta'), 'qt_eta')}</span>
          </div>
          <div class="row big">
            <span class="dest">{q.destination ?? t('quantum.travel')}</span>
            <span class="eta">{telemetry.text('qt_eta')}</span>
          </div>
          <div class="track"><div class="fill" style:width="{clamp01(q.progress) * 100}%"></div></div>
          <div class="row">
            <span class="label active">{t('quantum.active')}</span>
            <span class="left">{t('quantum.left', { distance: telemetry.text('qt_dist') })}<b>{percent(clamp01(q.progress))}</b></span>
          </div>
        </div>
      {:else}
        <div class={['card', { ready }]}>
          <div class="row">
            {#if phase === 'cooldown'}
              <span class="steps"><span class="done">{t('quantum.cooldown')}</span><span class="seconds">{Math.floor(q.phase_s ?? 0)} s</span></span>
            {:else}
              <span class="steps">
                {#each steps as step, i (step.key)}
                  {#if i > 0}<span class="arrow">→</span>{/if}
                  <span class={{ done: step.done, now: step.now, go: step.done && i === 2 }}>{t(step.key)}</span>
                {/each}
              </span>
            {/if}
            <!-- Star Citizen 5.0 names the target only when the jump begins; should it come earlier, it stands here. -->
            {#if q.destination}<span class="target">{q.destination}</span>{/if}
          </div>
          <div class="pair">
            {@render bar(t('quantum.spool'), q.spool)}
            {@render bar(t('quantum.calibration'), q.calibration)}
          </div>
        </div>
      {/if}
    </Tap>
  {:else}
    <div class="card compass"><Compass /></div>
  {/if}
</div>

<style>
  .nav-card { flex: none; height: calc(var(--fs) * 8.7); display: flex; min-width: 0; }
  /* The switch bar of the button stands inside the card's edge: it must not take height. */
  .nav-card > :global(.tap.tap) { flex: 1; min-width: 0; padding: 0; }
  .card {
    flex: 1;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    justify-content: space-evenly;
    padding: calc(var(--u) * 0.8) calc(var(--u) * 2);
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.6);
    background: var(--raised);
    overflow: hidden;
  }
  .jump { border-color: color-mix(in srgb, var(--info) 60%, var(--line)); background: color-mix(in srgb, var(--info) 8%, var(--raised)); }
  .ready { border-color: color-mix(in srgb, var(--ok) 60%, var(--line)); background: color-mix(in srgb, var(--ok) 7%, var(--raised)); }
  .row { display: flex; align-items: baseline; justify-content: space-between; gap: calc(var(--u) * 2); min-width: 0; line-height: 1.15; }
  .label { font-family: var(--font-display); font-size: var(--fs-s); font-weight: 600; letter-spacing: 0.06em; text-transform: uppercase; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .from { color: var(--info); }
  .big { font-family: var(--font-display); font-size: var(--fs-xl); font-weight: 600; line-height: 1.05; }
  .dest, .target { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; min-width: 0; }
  .eta { flex: none; color: var(--info); font-variant-numeric: tabular-nums; }
  .left { flex: none; font-family: var(--font-display); font-size: var(--fs-m); font-weight: 600; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .left b { margin-left: 0.6em; color: var(--info); font-weight: 600; }
  .track { flex: none; height: var(--bar); background: var(--track); border-radius: calc(var(--bar) / 2); overflow: hidden; }
  .jump .track { height: calc(var(--bar) * 1.3); }
  .fill { height: 100%; background: var(--info); border-radius: inherit; transition: width 120ms linear; }
  .steps { flex: none; display: flex; gap: 0.5em; font-family: var(--font-display); font-size: var(--fs-l); font-weight: 600; letter-spacing: 0.05em; text-transform: uppercase; white-space: nowrap; color: var(--dim); font-variant-numeric: tabular-nums; }
  .seconds { text-transform: none; }
  .done, .now { color: var(--info); }
  .now { animation: blink 1s steps(2) infinite; }
  .go { color: var(--ok); }
  .target { font-size: var(--fs-m); font-weight: 600; }
  .pair { display: grid; grid-template-columns: 1fr 1fr; gap: calc(var(--u) * 2); }
  .col { display: flex; flex-direction: column; gap: calc(var(--u) * 0.6); min-width: 0; }
  .pct { font-family: var(--font-display); font-size: var(--fs-l); font-weight: 600; font-variant-numeric: tabular-nums; line-height: 1; }
  .compass { --tape: calc(var(--fs) * 1.6); }
  :global([data-tablet='true']) .steps { font-size: var(--fs-m); letter-spacing: 0; gap: 0.35em; }
</style>
