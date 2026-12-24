<script lang="ts">
  // At the controls of a vehicle that sends no vehicle data.
  import { actions } from '../../lib/actions.svelte';
  import { VEHICLE } from '../../lib/actionlists';
  import { t, value } from '../../lib/i18n/index.svelte';
  import { nav } from '../../lib/nav.svelte';
  import { telemetry } from '../../lib/telemetry.svelte';
  import Around from './Around.svelte';
  import Controls from './Controls.svelte';
  import Extras from './Extras.svelte';
  import Vitals from './Vitals.svelte';
  import WeaponsBox from './WeaponsBox.svelte';

  const seat = $derived(telemetry.snap?.data.actor?.seat);
</script>

{#if !nav.more}
  <div class="p-main">
    <section class="p-values" style:--min="230px">
      <div class="p-fill">
        <div>
          <div class="vehicle">{seat?.vehicle || t('panel.vehicle')}</div>
          <div class="position">{value(seat?.position) || t('context.pilot')}</div>
          <p class="p-note">{t('pilot.no_vehicle_data')}</p>
        </div>
        <Vitals />
        <Around late />
      </div>
    </section>
    {#if actions.on}<Controls items={VEHICLE.map((action) => ({ action }))} />{/if}
  </div>
{:else}
  <div class="p-more"><WeaponsBox /><Extras vitals /></div>
{/if}

<style>
  .vehicle { font-family: var(--font-display); font-size: 15px; font-weight: 600; letter-spacing: 0.03em; text-transform: uppercase; color: var(--muted); }
  .position { margin: 2px 0 6px; font-family: var(--font-display); font-size: 40px; font-weight: 600; line-height: 1; color: var(--accent); }
</style>
