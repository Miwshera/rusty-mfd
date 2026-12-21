<script lang="ts">
  import Panel from '../components/Panel.svelte';
  import Readout from '../components/Readout.svelte';
  import Flags from '../components/Flags.svelte';
  import Meter from '../components/Meter.svelte';
  import Weapons from '../components/Weapons.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { seatTitle } from '../lib/format';
  import { t } from '../lib/i18n/index.svelte';

  const actor = $derived(telemetry.snap?.data.actor);
</script>

<div class="panels">
  <Panel title={seatTitle(actor, t('panel.turret'))} span={2} accent>
    <Weapons max={8} />
  </Panel>
  <Panel title={t('panel.fire_control')}>
    <Flags
      ids={['turret_light_amp', 'wpn_gimbal', 'wpn_stagger', 'wpn_prec_lines', 'wpn_lag_pip', 'wpn_single_pip']}
      columns={2}
    />
    <div class="cols">
      <Readout id="wpn_decoys" size="l" />
      <Readout id="wpn_noise" size="l" />
    </div>
  </Panel>
  <Panel title={t('panel.vitals')}>
    <Meter id="health" />
    <Meter id="oxygen" />
    <Readout id="heart_rate" size="l" />
  </Panel>
</div>
