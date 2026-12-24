<script lang="ts">
  // The tracked contract as a panel of its own, the giver in the head.
  import Panel from './Panel.svelte';
  import Contract from './Contract.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { display } from '../lib/profile.svelte';
  import { duration } from '../lib/format';
  import { t } from '../lib/i18n/index.svelte';

  const contract = $derived(telemetry.snap?.data.contract);
  const giver = $derived(contract?.giver);
  const now = $derived(telemetry.snap?.game_time_ms);
  const left = $derived(contract?.ends_at_unix_ms && now ? (contract.ends_at_unix_ms - now) / 1000 : undefined);
</script>

<Panel title={t('panel.contract')} stretch>
  {#snippet aside()}
    {#if display.tall || display.tablet}
      {#if left !== undefined}<span class={['tag', { crit: left < 300 }]}>{t('contract.left', { time: duration(left) })}</span>{/if}
    {:else if giver}<span class="tag">{giver}</span>{/if}
  {/snippet}
  <Contract full giver={false} />
</Panel>
