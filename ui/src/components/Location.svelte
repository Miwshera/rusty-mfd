<script lang="ts">
  import { telemetry } from '../lib/telemetry.svelte';
  import { t } from '../lib/i18n/index.svelte';

  const actor = $derived(telemetry.snap?.data.actor);
  const cs = $derived(telemetry.field('crime_stat'));
</script>

<div class="loc">
  {#if actor && actor.location.length}
    <div class="path">
      {#each actor.location as name, i (i)}
        {#if i > 0}<span class="sep">›</span>{/if}<span class={{ last: i === actor.location.length - 1 }}>{name}</span>
      {/each}
    </div>
  {:else}
    <div class="path dim">{t('location.unknown')}</div>
  {/if}
  <div class="law">
    {#if actor?.armistice_zone}<span class="chip ok">{t('location.armistice')}</span>{/if}
    {#if actor?.jurisdiction}<span class="chip">{actor.jurisdiction}</span>{/if}
    {#if cs?.value}<span class="chip crit">CS {cs.text}</span>{/if}
  </div>
</div>

<style>
  .loc { display: flex; flex-direction: column; gap: var(--u); min-width: 0; }
  .path { font-size: var(--fs-m); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; color: var(--muted); }
  .last { color: var(--text); font-weight: 600; }
  .sep { margin: 0 0.35em; color: var(--dim); }
  .dim { color: var(--dim); }
  .law { display: flex; flex-wrap: wrap; gap: calc(var(--u) * 0.6); }
  .chip { font-size: var(--fs-xs); letter-spacing: 0.06em; padding: 0.2em 0.6em; border: 1px solid var(--line); border-radius: 999px; color: var(--muted); }
  .ok { color: var(--ok); border-color: color-mix(in srgb, var(--ok) 50%, var(--line)); }
  .crit { color: #fff; background: var(--crit); border-color: var(--crit); }
</style>
