<script lang="ts">
  // Place and contract below the main values, where the phone is tall enough for them.
  import Contract from '../../components/Contract.svelte';
  import Location from '../../components/Location.svelte';
  import { telemetry } from '../../lib/telemetry.svelte';

  /** The page has more above it than others: the contract needs a taller phone. */
  let { late = false }: { late?: boolean } = $props();
  const contract = $derived(telemetry.snap?.data.contract);
</script>

<div class="p-room p-rule"><Location big /></div>
{#if contract}<div class={['p-room2', 'p-rule', { 'p-late': late }]}><Contract full giver={false} /></div>{/if}
