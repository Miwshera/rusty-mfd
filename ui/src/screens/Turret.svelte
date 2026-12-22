<script lang="ts">
  import Panel from '../components/Panel.svelte';
  import Readout from '../components/Readout.svelte';
  import Flags from '../components/Flags.svelte';
  import Meter from '../components/Meter.svelte';
  import Weapons from '../components/Weapons.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { Arranger, layout } from '../lib/layout.svelte';
  import { seatTitle } from '../lib/format';
  import { t } from '../lib/i18n/index.svelte';

  const actor = $derived(telemetry.snap?.data.actor);

  const designed = $derived(['weapons', 'fire_control', 'vitals']);
  const order = $derived(layout.order('turret', designed));
  const arr = new Arranger('turret', () => order);
</script>

<div class="panels">
  {#each order as id, i (id)}
    <div
      class={['cell', { picked: arr.from === i, over: arr.from !== null && arr.over === i && arr.over !== arr.from }]}
      data-slot={i}
      role="group"
      onpointerdown={(e) => arr.down(e, i)}
    >
      {@render panel(id)}
    </div>
  {/each}
</div>

<!-- The panels; their order is the user's arrangement (lib/layout.svelte.ts). -->
{#snippet panel(id: string)}
  {#if id === 'weapons'}
    <Panel title={seatTitle(actor, t('panel.turret'))} span={2} accent>
      <Weapons max={8} />
    </Panel>
  {:else if id === 'fire_control'}
    <Panel title={t('panel.fire_control')}>
      <Flags
        ids={['turret_light_amp', 'wpn_gimbal', 'wpn_stagger', 'wpn_prec_lines', 'wpn_lag_pip', 'wpn_single_pip']}
        columns={2}
      />
      <div class="cols">
        <Readout id="wpn_decoys" size="l" />
        <Readout id="wpn_noise" size="l" />
      </div>
    </Panel>
  {:else if id === 'vitals'}
    <Panel title={t('panel.vitals')}>
      <Meter id="health" />
      <Meter id="oxygen" />
      <Readout id="heart_rate" size="l" />
    </Panel>
  {/if}
{/snippet}

<style>
  /* A slot is only a marker for arranging: the panel inside is the grid item. */
  .cell { display: contents; }
</style>
