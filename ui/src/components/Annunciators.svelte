<script lang="ts">
  // The vehicle's warning panel.
  import { telemetry } from '../lib/telemetry.svelte';
  import { fieldLabel, t, value } from '../lib/i18n/index.svelte';

  const IDS = ['ann_pwr', 'ann_wpn', 'ann_thr', 'ann_shld', 'ann_cool', 'ann_qdrv', 'ann_radr', 'ann_prox', 'ann_hit', 'ann_misl'];

  // `stretch`: the lamps share the free height as large tiles.
  let { columns = 5, title = true, stretch = false }: { columns?: number; title?: boolean; stretch?: boolean } = $props();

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

{#if title}<div class="caption">{t('annunciator.title')}</div>{/if}
<div class={['ann', { stretch }]} style:--cols={columns}>
  {#each IDS as id (id)}
    {const r = $derived(telemetry.field(id))}
    <div class="cell {cls(r?.state)}" title={value(r?.text) ?? t('annunciator.no_data')}>{fieldLabel(telemetry.def(id), id)}</div>
  {/each}
</div>

<style>
  .caption {
    font-family: var(--font-display);
    font-size: var(--fs-s);
    font-weight: 600;
    color: var(--muted);
    letter-spacing: 0.06em;
    margin-bottom: calc(var(--u) * -0.4);
  }
  .ann {
    display: grid;
    grid-template-columns: repeat(var(--cols), minmax(0, 1fr));
    gap: calc(var(--u) * 0.6);
  }
  .ann.stretch { flex: 1; min-height: 0; grid-auto-rows: minmax(calc(var(--fs) * 1.8), 1fr); gap: var(--u); }
  .stretch .cell { display: flex; align-items: center; justify-content: center; font-size: var(--fs-m); }
  .cell {
    text-align: center;
    font-family: var(--font-display);
    font-size: var(--fs-s);
    font-weight: 600;
    letter-spacing: 0.08em;
    padding: calc(var(--u) * 0.5) 0;
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.5);
    background: var(--raised);
    color: var(--dim);
  }
  .nominal {
    color: var(--ok-text);
    border-color: color-mix(in srgb, var(--ok) 70%, var(--line));
    background: color-mix(in srgb, var(--ok) 14%, var(--panel));
  }
  .minor { color: #1a0e00; background: var(--warn); border-color: var(--warn); }
  .major { color: #fff; background: var(--crit); border-color: var(--crit); }
  .flash { animation: blink 0.6s steps(2) infinite; }
  .off { color: var(--dim); }
  .empty { opacity: 0.4; }
  :global([data-phone='true']) .ann { gap: 8px; }
  :global([data-phone='true']) .cell { padding: 7px 0; letter-spacing: 0.03em; border-radius: 6px; }
  :global([data-phone='true']) .off { color: var(--muted); }
</style>
