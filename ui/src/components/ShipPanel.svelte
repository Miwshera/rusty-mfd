<script lang="ts">
  // The ship as its crew sees it: shield sides, hull and warnings, so a gunner can tell the pilot
  // which side gets weak. In some turrets the game sends the ship only in certain modes (Argo
  // MOLE: only while mining); the panel keeps its place then.
  import Panel from './Panel.svelte';
  import Meter from './Meter.svelte';
  import Annunciators from './Annunciators.svelte';
  import ShieldFaces from './ShieldFaces.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { t } from '../lib/i18n/index.svelte';

  const data = $derived(telemetry.snap?.data);
  const vehicle = $derived(data?.present.vehicle ? data.vehicle : undefined);
</script>

<Panel title={vehicle?.name || data?.actor?.seat?.vehicle || t('panel.vehicle')} stretch center={!vehicle}>
  {#if vehicle}
    <ShieldFaces labels />
    <Meter id="shields" tone="info" />
    <Meter id="hull" />
    <Annunciators columns={5} />
  {:else}
    <p>{t('ship.no_data')}</p>
  {/if}
</Panel>

<style>
  p { margin: 0; text-align: center; color: var(--muted); }
</style>
