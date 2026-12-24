<script lang="ts">
  // At the controls of a vehicle that sends no vehicle data.
  import { actions } from '../../lib/actions.svelte';
  import { VEHICLE } from '../../lib/actionlists';
  import { t, value } from '../../lib/i18n/index.svelte';
  import { nav } from '../../lib/nav.svelte';
  import { telemetry } from '../../lib/telemetry.svelte';
  import Around from './Around.svelte';
  import { display } from '../../lib/profile.svelte';
  import Meter from '../../components/Meter.svelte';
  import Controls from './Controls.svelte';
  import Extras from './Extras.svelte';
  import Vitals from './Vitals.svelte';
  import WeaponsBox from './WeaponsBox.svelte';

  const seat = $derived(telemetry.snap?.data.actor?.seat);
</script>

{#snippet where()}
  <div>
    <div class="vehicle">{seat?.vehicle || t('panel.vehicle')}</div>
    <div class="position">{value(seat?.position) || t('context.pilot')}</div>
    <p class="p-note">{t('pilot.no_vehicle_data')}</p>
  </div>
{/snippet}

{#if !nav.more && display.wide}
  <div class={['w-main', { alone: !actions.on }]}>
    <section class="w-vals">
      <div class="w-stack">
        <div class="w-box where">{@render where()}</div>
        <div class="w-box w-fill vitals">{#each ['health', 'oxygen', 'hunger', 'thirst'] as id (id)}<Meter {id} size="xl" />{/each}</div>
      </div>
    </section>
    {#if actions.on}<div class="w-side"><Controls items={VEHICLE.map((action) => ({ action }))} /></div>{/if}
  </div>
{:else if !nav.more}
  <div class="p-main">
    <section class="p-values" style:--min="230px">
      <div class="p-fill">
        {@render where()}
        <Vitals />
        <Around late />
      </div>
    </section>
    {#if actions.on}<Controls items={VEHICLE.map((action) => ({ action }))} />{/if}
  </div>
{:else}
  <div class="p-more"><div class="p-cols"><WeaponsBox /><Extras vitals /></div></div>
{/if}

<style>
  .vehicle { font-family: var(--font-display); font-size: 15px; font-weight: 600; letter-spacing: 0.03em; text-transform: uppercase; color: var(--muted); }
  .position { margin: 2px 0 6px; font-family: var(--font-display); font-size: 40px; font-weight: 600; line-height: 1; color: var(--accent); }
  .alone { grid-template-columns: minmax(0, 1fr); }
  .alone .w-vals { margin-top: 0; }
  .vitals { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); align-content: space-evenly; gap: 2px 14px; }
  .where .position { font-size: clamp(26px, 11cqh, 40px); }
  @container (max-width: 240px) {
    .vitals { grid-template-columns: minmax(0, 1fr); }
    .where .position { font-size: 24px; margin: 0; }
  }
</style>
