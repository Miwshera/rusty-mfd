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
  import VitalsPanel from '../components/VitalsPanel.svelte';
  import SlotGrid, { type Slot, type Tall } from '../components/SlotGrid.svelte';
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
    ...(display.tall ? ['vitals'] : []),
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
  // High bars: rows of twelve for the weapons, the vitals below them.
  const groups = $derived(snap?.data.weapons?.groups.length ?? 0);
  const rows = $derived(!hasWeapons ? 0 : groups <= 1 ? 4 : groups <= 2 ? 5 : 7);
  const tall = $derived<Tall>({
    columns: '920fr 516fr 480fr 476fr',
    areas: [
      '1 / 1 / span 12 / span 1',
      '1 / 3 / span 12 / span 1',
      `1 / 2 / span ${contract ? 8 : 12} / span 1`,
      ...(hasWeapons ? [`1 / 4 / span ${rows} / span 1`] : []),
      ...(contract ? ['9 / 2 / span 4 / span 1'] : []),
      `${rows + 1} / 4 / span ${12 - rows} / span 1`,
    ],
  });
</script>

<SlotGrid screen="ground" {designed} {slots} {panel} {tall} />

<!-- The panels; which slot each one sits in is the user's arrangement (lib/layout.svelte.ts). -->
{#snippet panel(id: string)}
  {#if id === 'driving'}
    <Panel title={t('panel.driving')} accent stretch center>
      {#snippet aside()}
        {#if heading && !display.tall}<span class="tag warn">{t('head.heading', { deg: Math.round(heading.value ?? 0) })}</span>{/if}
      {/snippet}
      <div class="flight">
        <Readout id="speed" size="xl" />
        <div class="cols">
          <VerticalSpeed />
          <Readout id="g_current" size="l" />
        </div>
      </div>
      <Compass />
      <div class="cols fuel" style:--n={display.tall ? 1 : 2}>
        <Meter id="boost_reserves" tone={display.tall ? 'accent' : 'info'} size="xl" />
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
      {#if display.tall}<div class="lamps"><Annunciators columns={5} /></div>
      {:else}<Annunciators columns={2} title={false} stretch />{/if}
    </Panel>
  {:else if id === 'weapons' && hasWeapons}
    <Panel title={t('panel.weapons')} stretch center>
      {#snippet aside()}<WeaponsHead />{/snippet}
      <Weapons max={!display.tall ? 8 : snap?.alerts?.length ? 4 : 5} head={false} boxed columns={display.layout === 'wide' ? 2 : 1} />
    </Panel>
  {:else if id === 'vitals'}
    <VitalsPanel title={t('panel.vitals')} />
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
  :global([data-tall='true']) .flight .cols { flex-basis: calc(var(--fs) * 22); }
  .lamps { margin-top: auto; display: flex; flex-direction: column; gap: var(--u); }
  .fuel { margin-top: var(--u); gap: calc(var(--u) * 2) calc(var(--u) * 3); }
</style>
