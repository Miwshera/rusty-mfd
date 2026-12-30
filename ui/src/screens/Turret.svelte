<script lang="ts">
  import Panel from '../components/Panel.svelte';
  import Flags from '../components/Flags.svelte';
  import Weapons from '../components/Weapons.svelte';
  import WeaponsHead from '../components/WeaponsHead.svelte';
  import ShipPanel from '../components/ShipPanel.svelte';
  import LocationPanel from '../components/LocationPanel.svelte';
  import ContractPanel from '../components/ContractPanel.svelte';
  import SlotGrid, { type Slot, type Tall } from '../components/SlotGrid.svelte';
  import VitalsPanel from '../components/VitalsPanel.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { display } from '../lib/profile.svelte';
  import { seatTitle } from '../lib/format';
  import { hasWeapons } from '../lib/format';
  import { t, value } from '../lib/i18n/index.svelte';

  const actor = $derived(telemetry.snap?.data.actor);
  const contract = $derived(!!telemetry.snap?.data.contract);
  const armed = $derived(hasWeapons(telemetry.snap));
  const mode = $derived(value(telemetry.snap?.sub.operator_mode?.replaceAll('_', ' ')));
  // High bars also show the ship: the gunner sees which shield side gets weak.
  const designed = $derived(
    display.tall
      ? ['weapons', 'ship', 'fire_control', 'vitals', 'location', ...(contract ? ['contract'] : [])]
      : ['weapons', 'fire_control', 'vitals'],
  );
  // Rows of twelve for the weapons: they go before place and contract. Those two stand below each
  // other in the full width; only many groups leave too little height for that.
  const groups = $derived(telemetry.snap?.data.weapons?.groups.length ?? 0);
  const rows = $derived(groups <= 2 ? 5 : groups <= 4 ? 6 : 8);
  const stacked = $derived(contract && rows < 8);
  const tall = $derived<Tall>({
    columns: '424fr 424fr 680fr 864fr',
    areas: [
      `1 / 1 / span ${rows} / span 2`,
      '1 / 3 / span 12 / span 1',
      '1 / 4 / span 5 / span 1',
      '6 / 4 / span 7 / span 1',
      `${rows + 1} / 1 / span ${stacked ? 3 : 12 - rows} / span ${contract && !stacked ? 1 : 2}`,
      stacked ? `${rows + 4} / 1 / span ${9 - rows} / span 2` : `${rows + 1} / 2 / span ${12 - rows} / span 1`,
    ],
  });
  // Monitors: the weapons take the left over both rows, fire control and vitals stack right.
  const slots: Slot[] = [
    { wide: 7, rows: 2, portrait: 2, bar: 1.6 },
    { wide: 5, portrait: 2, bar: 1.3 },
    { wide: 5, portrait: 2, bar: 1 },
  ];
  const FIRE = ['turret_light_amp', 'wpn_gimbal', 'wpn_stagger', 'wpn_prec_lines', 'wpn_lag_pip', 'wpn_single_pip'];
</script>

<SlotGrid screen="turret" {designed} {slots} {panel} {tall} />

<!-- The panels; which slot each one sits in is the user's arrangement (lib/layout.svelte.ts). -->
{#snippet panel(id: string)}
  {#if id === 'weapons' && display.tall}
    <Panel title={seatTitle(actor, t('panel.turret'))} accent stretch center={!armed}>
      {#snippet aside()}
        {#if armed && mode && telemetry.snap?.sub.operator_mode !== 'TURRET'}<span class="tag warn">{mode}</span>{/if}
        {#if armed}<WeaponsHead />{/if}
      {/snippet}
      {#if armed}<Weapons max={telemetry.snap?.alerts?.length ? 7 : 8} head={false} boxed countermeasures={false} />
      {:else}<div class="modebox"><div class="mode">{mode ?? t('panel.turret')}</div></div>{/if}
    </Panel>
  {:else if id === 'ship'}
    <ShipPanel />
  {:else if id === 'location'}
    <LocationPanel />
  {:else if id === 'contract' && contract}
    <ContractPanel />
  {:else if id === 'weapons'}
    <Panel title={seatTitle(actor, t('panel.turret'))} accent stretch>
      {#snippet aside()}<WeaponsHead />{/snippet}
      <Weapons max={8} head={false} boxed countermeasures={false} />
    </Panel>
  {:else if id === 'fire_control'}
    <Panel title={t('panel.fire_control')} stretch>
      <Flags ids={FIRE} columns={display.layout === 'portrait' ? 3 : 2} stretch />
    </Panel>
  {:else if id === 'vitals'}
    <VitalsPanel title={t('panel.vitals')} />
  {/if}
{/snippet}

<style>
  .modebox { container-type: inline-size; }
  .mode {
    font-family: var(--font-display);
    font-size: min(calc(var(--fs) * 3.6), 12cqi);
    font-weight: 700;
    line-height: 1;
    letter-spacing: 0.04em;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    color: var(--accent);
  }
</style>
