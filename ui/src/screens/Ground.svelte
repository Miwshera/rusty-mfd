<script lang="ts">
  // Driving a ground or hover vehicle (rover, tank, hover bike): speed, heading and fuel, without
  // the spaceship things (radar altitude, landing gear, quantum drive, flight control). Chosen by
  // App.svelte for a pilot in such a vehicle that sends vehicle data; one without gets Seat.svelte.
  import Panel from '../components/Panel.svelte';
  import Meter from '../components/Meter.svelte';
  import Readout from '../components/Readout.svelte';
  import Flags from '../components/Flags.svelte';
  import Annunciators from '../components/Annunciators.svelte';
  import Location from '../components/Location.svelte';
  import Weapons from '../components/Weapons.svelte';
  import WeaponsHead from '../components/WeaponsHead.svelte';
  import Compass from '../components/Compass.svelte';
  import VerticalSpeed from '../components/VerticalSpeed.svelte';
  import SlotGrid, { type Slot } from '../components/SlotGrid.svelte';
  import ContractPanel from '../components/ContractPanel.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { display } from '../lib/profile.svelte';
  import { hasWeapons as armed } from '../lib/format';
  import { t } from '../lib/i18n/index.svelte';
  import { SWITCHES } from '../lib/actionlists';

  const snap = $derived(telemetry.snap);
  const vehicle = $derived(snap?.data.vehicle);
  const hasWeapons = $derived(armed(snap));
  const heading = $derived(telemetry.field('heading'));

  // Power to the systems, plus the switches a driver uses.
  const SYSTEMS = [
    'pwr_plants', 'pwr_engines', 'pwr_shields', 'pwr_weapons', 'pwr_coolers', 'pwr_life_support',
    'pwr_sensors', 'pwr_shield_emitters', 'pwr_gravity_gen', 'lights', 'doors_lock', 'ifcs_speed_limiter',
  ];
  // Only what the vehicle reports counts: "8/11 ON".
  const systemsOn = $derived.by(() => {
    const known = SYSTEMS.map((id) => telemetry.field(id)).filter((r) => r?.on !== undefined);
    return { on: known.filter((r) => r?.on).length, total: known.length };
  });

  const contract = $derived(!!snap?.data.contract);
  const designed = $derived([
    'driving',
    'systems',
    'vehicle',
    ...(hasWeapons ? ['weapons'] : []),
    ...(contract ? ['contract'] : []),
  ]);
  // Monitors: driving, systems and vehicle on top; weapons and contract below (sharing the row,
  // or one of them alone; without both the top row takes the height).
  const slots = $derived<Slot[]>([
    { wide: 5, portrait: 2, bar: 2.2 },
    { wide: 4, portrait: 1, bar: 1.8 },
    { wide: 3, portrait: 1, bar: 1.1 },
    ...(hasWeapons ? [{ wide: contract ? 7 : 12, portrait: 2 as const, bar: 1.4 }] : []),
    ...(contract ? [{ wide: hasWeapons ? 5 : 12, portrait: 2 as const, bar: 1.3 }] : []),
  ]);
</script>

<SlotGrid screen="ground" {designed} {slots} {panel} />

<!-- The panels; which slot each one sits in is the user's arrangement (lib/layout.svelte.ts). -->
{#snippet panel(id: string)}
  {#if id === 'driving'}
    <Panel title={t('panel.driving')} accent stretch center>
      {#snippet aside()}
        {#if heading}<span class="tag warn">{t('head.heading', { deg: Math.round(heading.value ?? 0) })}</span>{/if}
      {/snippet}
      <div class="flight">
        <Readout id="speed" size="xl" />
        <div class="cols">
          <VerticalSpeed />
          <Readout id="g_current" size="l" />
        </div>
      </div>
      <Compass />
      <div class="cols fuel">
        <Meter id="boost_reserves" tone="info" size="xl" />
        <Meter id="h2_fuel" size="xl" />
      </div>
      {#snippet foot()}<Location inline />{/snippet}
    </Panel>
  {:else if id === 'systems'}
    <Panel title={t('panel.systems')} stretch>
      {#snippet aside()}
        {#if systemsOn.total}<span class="tag warn">{t('head.systems_on', systemsOn)}</span>{/if}
      {/snippet}
      <Flags ids={SYSTEMS} columns={3} stretch actions={SWITCHES} />
    </Panel>
  {:else if id === 'vehicle'}
    <Panel title={vehicle?.name || t('panel.vehicle')} stretch>
      <Meter id="hull" size="xl" />
      <Annunciators columns={2} title={false} stretch />
    </Panel>
  {:else if id === 'weapons' && hasWeapons}
    <Panel title={t('panel.weapons')} stretch center>
      {#snippet aside()}<WeaponsHead />{/snippet}
      <Weapons max={8} head={false} boxed columns={display.layout === 'wide' ? 2 : 1} />
    </Panel>
  {:else if id === 'contract' && contract}
    <ContractPanel />
  {/if}
{/snippet}

<style>
  .flight {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: calc(var(--u) * 3);
    flex-wrap: wrap;
  }
  .flight .cols { flex: 0 1 calc(var(--fs) * 16); }
  .fuel { margin-top: var(--u); gap: calc(var(--u) * 2) calc(var(--u) * 3); }
</style>
