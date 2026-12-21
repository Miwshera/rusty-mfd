<script lang="ts">
  import Panel from '../components/Panel.svelte';
  import Meter from '../components/Meter.svelte';
  import Readout from '../components/Readout.svelte';
  import Flags from '../components/Flags.svelte';
  import Location from '../components/Location.svelte';
  import Contract from '../components/Contract.svelte';

  import { telemetry } from '../lib/telemetry.svelte';
  import { t } from '../lib/i18n/index.svelte';

  let { eva = false }: { eva?: boolean } = $props();
  const contract = $derived(telemetry.snap?.data.contract);
</script>

<div class="panels">
  <Panel title={t(eva ? 'panel.eva_vitals' : 'panel.vitals')} span={2}>
    <div class="cols">
      <Meter id="health" />
      <Meter id="oxygen" />
      <Meter id="hunger" />
      <Meter id="thirst" />
    </div>
    <div class="cols" style:--n={3}>
      <Readout id="heart_rate" size="l" />
      <Readout id="body_temp" size="l" />
      <Readout id="intoxication" size="l" />
    </div>
  </Panel>
  <Panel title={t('panel.environment')}>
    <div class="cols">
      <Readout id="ext_temp" />
      <Readout id="gravity" />
      <Readout id="pressure" />
      <Readout id="ambient_radiation" />
    </div>
    <Flags ids={['breathable', 'armistice_zone']} columns={2} />
  </Panel>
  <Panel title={t('panel.location')}>
    <Location />
    <Readout id="uec" size="l" />
  </Panel>
  {#if contract}
    <Panel title={t('panel.contract')}>
      <Contract />
    </Panel>
  {/if}
</div>
