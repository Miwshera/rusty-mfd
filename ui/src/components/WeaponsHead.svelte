<script lang="ts">
  // The weapon preset and how many weapons are ready, for a panel head.
  import { telemetry } from '../lib/telemetry.svelte';
  import { t } from '../lib/i18n/index.svelte';

  const w = $derived(telemetry.snap?.data.weapons);
  const allReady = $derived(!!w && w.groups.length > 0 && w.groups.every((g) => g.ready === g.count));
</script>

{#if w}
  <span class="tag">{w.preset_name || t('weapons.preset', { n: w.preset_index + 1 })}</span>
  <span class={['tag', { ok: allReady }]}
    >{t('weapons.ready', { ready: telemetry.text('wpn_ready_count'), total: telemetry.text('wpn_total_count') })}</span
  >
{/if}
