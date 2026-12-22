<script lang="ts">
  // The tracked contract as a panel of its own, the giver in the head.
  import Panel from './Panel.svelte';
  import Contract from './Contract.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { t } from '../lib/i18n/index.svelte';

  const giver = $derived(telemetry.snap?.data.contract?.giver);
</script>

<Panel title={t('panel.contract')} stretch>
  {#snippet aside()}
    {#if giver}<span class="tag">{giver}</span>{/if}
  {/snippet}
  <Contract full giver={false} />
</Panel>
