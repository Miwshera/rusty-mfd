<script lang="ts">
  import { telemetry } from '../lib/telemetry.svelte';
  import { duration } from '../lib/format';
  import { t } from '../lib/i18n/index.svelte';

  const c = $derived(telemetry.snap?.data.contract);
  const gameNow = $derived(telemetry.snap?.game_time_ms);
  const left = $derived(c?.ends_at_unix_ms && gameNow ? (c.ends_at_unix_ms - gameNow) / 1000 : undefined);
</script>

{#if c}
  <div class="contract">
    <div class="title">{c.title}</div>
    {#if c.objective}<div class="obj">{c.objective}</div>{/if}
    <div class="meta">
      <span>{t('contract.objectives', { done: c.completed, total: c.total })}</span>
      {#if left !== undefined}<span class={{ late: left < 300 }}>{t('contract.left', { time: duration(left) })}</span>{/if}
    </div>
  </div>
{:else}
  <div class="none">{t('contract.none')}</div>
{/if}

<style>
  .contract { display: flex; flex-direction: column; gap: calc(var(--u) * 0.6); min-width: 0; }
  .title { font-size: var(--fs-m); font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .obj { font-size: var(--fs-s); color: var(--accent); display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .meta { display: flex; justify-content: space-between; font-size: var(--fs-xs); color: var(--muted); }
  .late { color: var(--warn); }
  .none { color: var(--dim); font-size: var(--fs-s); }
</style>
