<script lang="ts">
  // The ship as a passenger with a job sees it: shield sides and hull. Beside each other where
  // room is short (`compact`), else the ring large with the hull below.
  import Meter from '../../components/Meter.svelte';
  import ShieldFaces from '../../components/ShieldFaces.svelte';
  import { display } from '../../lib/profile.svelte';
  import { telemetry } from '../../lib/telemetry.svelte';
  import { t } from '../../lib/i18n/index.svelte';

  /** `bars`: on its side, the ring stands elsewhere. */
  let { compact = false, bars = false }: { compact?: boolean; bars?: boolean } = $props();
  const vehicle = $derived(telemetry.snap?.data.present.vehicle);
</script>

{#if display.wide}
  {#if vehicle && !bars}<div class="w-box w-fill w-ring"><ShieldFaces labels /></div>{/if}
  <div class={['w-box', 'w-bars', { 'w-fill': bars || !vehicle }]}>
    {#if vehicle}<Meter id="hull" size="xl" />
    {:else}<p class="p-note">{t('ship.no_data')}</p>{/if}
  </div>
{:else if !vehicle}
  <div class="none"><p class="p-note">{t('ship.no_data')}</p></div>
{:else if compact}
  <div class="compact">
    <div class="bars"><div class="instead"><Meter id="shields" size="xl" tone="info" /></div><Meter id="hull" size="xl" /></div>
    <ShieldFaces labels />
  </div>
{:else}
  <div class="large">
    <ShieldFaces labels />
    <div class="p-rule"><Meter id="hull" size="xl" /></div>
  </div>
{/if}

<style>
  .none { height: 100%; display: grid; place-items: center; text-align: center; }
  .compact { --ring: clamp(58px, min(24cqw, 48cqh), 110px); height: 100%; display: grid; grid-template-columns: minmax(0, 0.9fr) minmax(0, 1.1fr); align-items: center; gap: 8px; }
  .bars { display: flex; flex-direction: column; gap: 12px; }
  /* The shields as a bar only where the ring has no room. */
  .instead { display: none; }
  .large { --ring: clamp(84px, min(48cqw, 42cqh), 220px); --side: 28px; height: 100%; display: flex; flex-direction: column; gap: 8px; }
  /* No height left for the ring: the two bars beside each other. */
  @container (max-height: 124px) {
    .instead { display: block; }
    .compact { grid-template-columns: minmax(0, 1fr); }
    .compact > :global(:not(.bars)) { display: none; }
    .bars { flex-direction: row; gap: 16px; }
    .bars > :global(*) { flex: 1; min-width: 0; }
  }
</style>
