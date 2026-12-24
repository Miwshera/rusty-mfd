<script lang="ts">
  // In a turret. The game offers no actions here: the gunner reads, and warns the pilot.
  import Flags from '../../components/Flags.svelte';
  import Panel from '../../components/Panel.svelte';
  import Weapons from '../../components/Weapons.svelte';
  import WeaponsHead from '../../components/WeaponsHead.svelte';
  import { hasWeapons } from '../../lib/format';
  import { t, value } from '../../lib/i18n/index.svelte';
  import { nav } from '../../lib/nav.svelte';
  import { telemetry } from '../../lib/telemetry.svelte';
  import Extras from './Extras.svelte';
  import ShipValues from './ShipValues.svelte';

  /** More groups than this stand on the second page. */
  const MAX = 3;
  const armed = $derived(hasWeapons(telemetry.snap));
  const groups = $derived(telemetry.snap?.data.weapons?.groups.length ?? 0);
  const mode = $derived(value(telemetry.snap?.sub.operator_mode?.replaceAll('_', ' ')));
  const FIRE = ['turret_light_amp', 'wpn_gimbal', 'wpn_stagger', 'wpn_prec_lines', 'wpn_lag_pip', 'wpn_single_pip'];
</script>

{#if !nav.more}
  <div class="p-main">
    <Panel title={t(armed ? 'panel.weapons' : 'panel.turret')}>
      {#snippet aside()}{#if armed}<WeaponsHead />{/if}{/snippet}
      {#if armed}
        <Weapons max={MAX} head={false} boxed countermeasures={false} />
        {#if groups > MAX}<span class="rest">+{groups - MAX}</span>{/if}
      {:else}<div class="mode">{mode ?? t('panel.turret')}</div>{/if}
    </Panel>
    <section class="p-values" style:--min="250px"><ShipValues /></section>
  </div>
{:else}
  <div class="p-more">
    {#if groups > MAX}
      <Panel title={t('panel.weapons')}>
        {#snippet aside()}<WeaponsHead />{/snippet}
        <Weapons max={20} head={false} boxed countermeasures={false} />
      </Panel>
    {/if}
    <Panel title={t('panel.fire_control')}><Flags ids={FIRE} columns={3} /></Panel>
    <Extras warnings vitals />
  </div>
{/if}

<style>
  .mode { font-family: var(--font-display); font-size: 40px; font-weight: 600; line-height: 1; text-transform: uppercase; color: var(--accent); }
  .rest { align-self: flex-end; font-family: var(--font-display); font-weight: 600; color: var(--muted); }
</style>
