<script lang="ts">
  // Driving a ground or hover vehicle that sends vehicle data.
  import Flags from '../../components/Flags.svelte';
  import Meter from '../../components/Meter.svelte';
  import Panel from '../../components/Panel.svelte';
  import Readout from '../../components/Readout.svelte';
  import VerticalSpeed from '../../components/VerticalSpeed.svelte';
  import { planetBelow, shortSpeed } from '../../lib/format';
  import { t } from '../../lib/i18n/index.svelte';
  import { nav } from '../../lib/nav.svelte';
  import { telemetry } from '../../lib/telemetry.svelte';
  import Around from './Around.svelte';
  import { display } from '../../lib/profile.svelte';
  import Controls from './Controls.svelte';
  import Extras from './Extras.svelte';
  import WeaponsBox from './WeaponsBox.svelte';

  // Long figures get smaller, so they stay clear of the heading.
  const fit = $derived(Math.min(1, 6 / (shortSpeed(telemetry.field('speed')) ?? telemetry.text('speed')).split(' ')[0].length));
  const LAMPS = ['pwr_engines', 'pwr_shields', 'pwr_weapons', 'lights', 'doors_lock', 'ifcs_speed_limiter'];
</script>

{#if !nav.more && display.wide}
  <div class="w-main">
    <section class="w-vals">
      <div class="w-stack">
        <div class="w-box p-row head" style:--big="{44 * fit}px">
          <Readout id="speed" size="xl" />
          {#if planetBelow(telemetry.snap)}<Readout id="heading" size="l" />{/if}
        </div>
        <div class="w-box w-fill w-bars"><Meter id="hull" size="xl" /><Meter id="boost_reserves" size="xl" /><Meter id="h2_fuel" size="xl" /></div>
      </div>
    </section>
    <div class="w-side"><Controls columns={2} items={LAMPS.map((lamp) => ({ lamp }))} /></div>
  </div>
{:else if !nav.more}
  <div class="p-main">
    <section class="p-values" style:--min="230px">
      <div class="p-fill">
        <div class="p-row" style:--big="{48 * fit}px">
          <Readout id="speed" size="xl" />
          {#if planetBelow(telemetry.snap)}<Readout id="heading" size="l" />{/if}
        </div>
        <Meter id="hull" size="xl" />
        <Meter id="boost_reserves" size="xl" />
        <Meter id="h2_fuel" size="xl" />
        <Around late />
      </div>
    </section>
    <Controls columns={2} items={LAMPS.map((lamp) => ({ lamp }))} />
  </div>
{:else}
  <div class="p-more"><div class="p-cols">
    <Panel><div class="p-pairs"><VerticalSpeed /><Readout id="g_current" size="l" /></div></Panel>
    <WeaponsBox />
    <Extras warnings vitals />
    <Panel title={t('panel.systems')}>
      <Flags ids={['pwr_plants', 'pwr_coolers', 'pwr_life_support', 'pwr_sensors', 'pwr_shield_emitters', 'pwr_gravity_gen']} columns={3} />
    </Panel>
  </div></div>
{/if}

<style>
  .head { gap: 8px; }
  @container (max-width: 240px) { .head { --big: 34px !important; --value: 22px; } }
</style>
