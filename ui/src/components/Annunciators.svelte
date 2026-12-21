<script lang="ts">
  // The vehicle's warning panel.
  import { telemetry } from '../lib/telemetry.svelte';
  import { fieldLabel, t, value } from '../lib/i18n/index.svelte';

  const IDS = ['ann_pwr', 'ann_wpn', 'ann_thr', 'ann_shld', 'ann_cool', 'ann_qdrv', 'ann_radr', 'ann_prox', 'ann_hit', 'ann_misl'];

  let { columns = 5 }: { columns?: number } = $props();

  function cls(state: string | undefined): string {
    switch (state) {
      case 'NOMINAL': return 'nominal';
      case 'MINOR_ON': return 'minor';
      case 'MINOR_FLASHING': return 'minor flash';
      case 'MAJOR_ON': return 'major';
      case 'MAJOR_FLASHING': return 'major flash';
      case 'OFF': return 'off';
      default: return 'empty';
    }
  }
</script>

<div class="ann" style:--cols={columns}>
  {#each IDS as id (id)}
    {const r = $derived(telemetry.field(id))}
    <div class="cell {cls(r?.state)}" title={value(r?.text) ?? t('annunciator.no_data')}>{fieldLabel(telemetry.def(id), id)}</div>
  {/each}
</div>

<style>
  .ann {
    display: grid;
    grid-template-columns: repeat(var(--cols), minmax(0, 1fr));
    gap: calc(var(--u) * 0.6);
  }
  .cell {
    text-align: center;
    font-size: var(--fs-xs);
    font-weight: 600;
    letter-spacing: 0.08em;
    padding: calc(var(--u) * 0.7) 0;
    border-radius: calc(var(--radius) * 0.5);
    background: var(--track);
    color: var(--dim);
  }
  .nominal { color: var(--ok); background: color-mix(in srgb, var(--ok) 12%, var(--track)); }
  .minor { color: var(--bg); background: var(--warn); }
  .major { color: #fff; background: var(--crit); }
  .flash { animation: blink 0.6s steps(2) infinite; }
  .off { color: var(--dim); }
  .empty { opacity: 0.4; }
</style>
