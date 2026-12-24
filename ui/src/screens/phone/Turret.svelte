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
  import { display } from '../../lib/profile.svelte';
  import ShieldFaces from '../../components/ShieldFaces.svelte';
  import Extras from './Extras.svelte';
  import ShipValues from './ShipValues.svelte';

  /** More groups than this stand on the second page. */
  const MAX = $derived(display.wide && display.height < 370 ? 2 : 3);
  const ship = $derived(!!telemetry.snap?.data.present.vehicle);
  const armed = $derived(hasWeapons(telemetry.snap));
  const groups = $derived(telemetry.snap?.data.weapons?.groups.length ?? 0);
  const mode = $derived(value(telemetry.snap?.sub.operator_mode?.replaceAll('_', ' ')));
  const FIRE = ['turret_light_amp', 'wpn_gimbal', 'wpn_stagger', 'wpn_prec_lines', 'wpn_lag_pip', 'wpn_single_pip'];
</script>

{#snippet weapons()}
  <Panel title={t(armed ? 'panel.weapons' : 'panel.turret')}>
    {#snippet aside()}{#if armed}{#if display.wide && groups > MAX}<span class="rest">+{groups - MAX}</span>{/if}<WeaponsHead />{/if}{/snippet}
    {#if armed}
      <Weapons max={MAX} head={false} boxed countermeasures={false} />
      {#if !display.wide && groups > MAX}<span class="rest">+{groups - MAX}</span>{/if}
    {:else}<div class="mode">{mode ?? t('panel.turret')}</div>{/if}
  </Panel>
{/snippet}

{#if !nav.more && display.wide}
  <div class="w-main">
    <section class="w-vals">
      <div class="w-stack">
        {@render weapons()}
        {#if ship}<ShipValues bars />{/if}
      </div>
    </section>
    <div class="w-side">
      <div class="w-box w-fill w-ring w-large">
        {#if ship}<ShieldFaces labels />{:else}<div class="w-note"><p class="p-note">{t('ship.no_data')}</p></div>{/if}
      </div>
    </div>
  </div>
{:else if !nav.more}
  <div class="p-main">
    {@render weapons()}
    <section class="p-values" style:--min="250px"><ShipValues /></section>
  </div>
{:else}
  <div class="p-more"><div class="p-cols">
    {#if groups > MAX}
      <Panel title={t('panel.weapons')}>
        {#snippet aside()}<WeaponsHead />{/snippet}
        <Weapons max={20} head={false} boxed countermeasures={false} />
      </Panel>
    {/if}
    <Panel title={t('panel.fire_control')}><Flags ids={FIRE} columns={3} /></Panel>
    <Extras warnings vitals />
  </div></div>
{/if}

<style>
  .mode { font-family: var(--font-display); font-size: 40px; font-weight: 600; line-height: 1; text-transform: uppercase; color: var(--accent); }
  .rest { align-self: flex-end; font-family: var(--font-display); font-weight: 600; color: var(--muted); }
</style>
