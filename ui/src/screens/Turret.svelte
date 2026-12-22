<script lang="ts">
  import Panel from '../components/Panel.svelte';
  import Flags from '../components/Flags.svelte';
  import Weapons from '../components/Weapons.svelte';
  import WeaponsHead from '../components/WeaponsHead.svelte';
  import SlotGrid, { type Slot } from '../components/SlotGrid.svelte';
  import VitalsPanel from '../components/VitalsPanel.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { display } from '../lib/profile.svelte';
  import { seatTitle } from '../lib/format';
  import { t } from '../lib/i18n/index.svelte';

  const actor = $derived(telemetry.snap?.data.actor);
  const designed = ['weapons', 'fire_control', 'vitals'];
  // Monitors: the weapons take the left over both rows, fire control and vitals stack right.
  const slots: Slot[] = [
    { wide: 7, rows: 2, portrait: 2, bar: 1.6 },
    { wide: 5, portrait: 2, bar: 1.3 },
    { wide: 5, portrait: 2, bar: 1 },
  ];
  const FIRE = ['turret_light_amp', 'wpn_gimbal', 'wpn_stagger', 'wpn_prec_lines', 'wpn_lag_pip', 'wpn_single_pip'];
</script>

<SlotGrid screen="turret" {designed} {slots} {panel} />

<!-- The panels; which slot each one sits in is the user's arrangement (lib/layout.svelte.ts). -->
{#snippet panel(id: string)}
  {#if id === 'weapons'}
    <Panel title={seatTitle(actor, t('panel.turret'))} accent stretch>
      {#snippet aside()}<WeaponsHead />{/snippet}
      <Weapons max={8} head={false} boxed />
    </Panel>
  {:else if id === 'fire_control'}
    <Panel title={t('panel.fire_control')} stretch>
      <Flags ids={FIRE} columns={display.layout === 'portrait' ? 3 : 2} stretch />
    </Panel>
  {:else if id === 'vitals'}
    <VitalsPanel title={t('panel.vitals')} />
  {/if}
{/snippet}
