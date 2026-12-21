<script lang="ts">
  import Panel from '../components/Panel.svelte';
  import Readout from '../components/Readout.svelte';
  import Meter from '../components/Meter.svelte';
  import Location from '../components/Location.svelte';
  import Contract from '../components/Contract.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { seatTitle } from '../lib/format';
  import { t, value } from '../lib/i18n/index.svelte';

  const actor = $derived(telemetry.snap?.data.actor);
  const mode = $derived(value(telemetry.snap?.sub.operator_mode?.replaceAll('_', ' ')) ?? t('crew.station'));
</script>

<div class="panels">
  <Panel title={seatTitle(actor, t('panel.seat'))} span={2} accent>
    <div class="mode">{mode}</div>
    <div class="cols" style:--n={3}>
      <Readout id="crew_role" />
      <Readout id="veh_name" />
      <Readout id="hull" />
    </div>
  </Panel>
  <Panel title={t('panel.vitals')}>
    <Meter id="health" />
    <Meter id="oxygen" />
    <Readout id="heart_rate" />
  </Panel>
  <Panel title={t('panel.location')}>
    <Location />
  </Panel>
  <Panel title={t('panel.contract')}>
    <Contract />
  </Panel>
</div>

<style>
  .mode { font-size: var(--fs-xxl); font-weight: 700; color: var(--accent); letter-spacing: 0.04em; line-height: 1; }
</style>
