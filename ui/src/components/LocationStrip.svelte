<script lang="ts">
  // Place and contract in one short panel, under the emotes on bar displays.
  import Panel from './Panel.svelte';
  import Location from './Location.svelte';
  import Contract from './Contract.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { display } from '../lib/profile.svelte';
  import { t } from '../lib/i18n/index.svelte';

  const contract = $derived(telemetry.snap?.data.contract);
</script>

{#if display.tall}
  <Panel>
    <div class="strip">
      <Location inline />
      {#if contract}<Contract line />{/if}
    </div>
  </Panel>
{:else}
  <Panel title={t('panel.location')}>
    <div class="strip">
      <Location inline />
      {#if contract}<Contract />{/if}
    </div>
  </Panel>
{/if}

<style>
  .strip { display: flex; flex-direction: column; gap: var(--u); }
</style>
