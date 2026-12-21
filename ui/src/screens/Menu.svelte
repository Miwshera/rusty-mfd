<script lang="ts">
  import Panel from '../components/Panel.svelte';
  import Readout from '../components/Readout.svelte';
  import Location from '../components/Location.svelte';
  import Contract from '../components/Contract.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { t } from '../lib/i18n/index.svelte';

  const kind = $derived(telemetry.snap?.context.kind);
  const title = $derived(t(kind === 'loading' ? 'menu.loading' : kind === 'menu' ? 'menu.main' : 'menu.in_game'));
</script>

<div class="panels">
  <Panel span={2}>
    <div class="hero">
      <div class={["title", { loading: kind === 'loading' }]}>{title}</div>
      <div class="sub muted">{telemetry.snap?.data.actor?.player_name ?? ''}</div>
    </div>
  </Panel>
  <Panel title={t('panel.location')}>
    <Location />
    <Readout id="uec" size="l" />
  </Panel>
  <Panel title={t('panel.contract')}>
    <Contract />
  </Panel>
</div>

<style>
  .hero { display: flex; flex-direction: column; justify-content: center; flex: 1; }
  .title { font-size: var(--fs-xxl); font-weight: 700; letter-spacing: 0.04em; }
  .loading { animation: pulse 1.6s ease-in-out infinite; }
  .sub { font-size: var(--fs-l); }
</style>
