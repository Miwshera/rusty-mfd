<script lang="ts">
  import Panel from '../components/Panel.svelte';
  import Readout from '../components/Readout.svelte';
  import SlotGrid, { type Slot } from '../components/SlotGrid.svelte';
  import VitalsPanel from '../components/VitalsPanel.svelte';
  import LocationPanel from '../components/LocationPanel.svelte';
  import ContractPanel from '../components/ContractPanel.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { seatTitle } from '../lib/format';
  import { t, value } from '../lib/i18n/index.svelte';
  import ActionGrid from '../components/ActionGrid.svelte';
  import { actions } from '../lib/actions.svelte';
  import { MODES, MODE_ACTIONS, SEATED } from '../lib/actionlists';
  import { display } from '../lib/profile.svelte';
  import type { MessageKey } from '../lib/i18n/en';

  const actor = $derived(telemetry.snap?.data.actor);
  const mode = $derived(value(telemetry.snap?.sub.operator_mode?.replaceAll('_', ' ')) ?? t('crew.station'));
  const contract = $derived(!!telemetry.snap?.data.contract);
  const opMode = $derived(telemetry.snap?.sub.operator_mode);
  // Game actions on: the station gets its mode switch and the current mode's buttons; the
  // character's buttons get a panel of their own (on the bar: under the vitals).
  const touch = $derived(actions.on);
  const bar = $derived(display.layout === 'bar');
  const tr = <T extends { label: MessageKey }>(list: T[]) => list.map((a) => ({ ...a, label: t(a.label) }));
  const modes = $derived(tr(MODES).map((m) => ({ ...m, active: m.mode === opMode })));
  const modeActions = $derived(tr(MODE_ACTIONS[opMode ?? ''] ?? []));
  const character = $derived(tr(SEATED));
  const designed = $derived(
    touch
      ? bar
        ? ['seat', 'vitals']
        : ['seat', 'vitals', 'actions', 'location', ...(contract ? ['contract'] : [])]
      : ['seat', 'vitals', 'location', ...(contract ? ['contract'] : [])],
  );
  // Monitors: the station and the vitals on top, location and contract below.
  const slots = $derived<Slot[]>(
    touch
      ? [
          { wide: 8, rows: 2, portrait: 2, bar: 2.4 },
          { wide: 4, portrait: 1, bar: 1 },
          { wide: 4, portrait: 1, bar: 1 },
          { wide: contract ? 6 : 12, portrait: 1, bar: 1 },
          { wide: 6, portrait: 1, bar: 1 },
        ]
      : [
          { wide: 7, portrait: 2, bar: 1.6 },
          { wide: 5, portrait: 1, bar: 1.1 },
          { wide: contract ? 6 : 12, portrait: 1, bar: 1.1 },
          { wide: 6, portrait: 2, bar: 1 },
        ],
  );
</script>

<SlotGrid screen="crew" {designed} {slots} {panel} />

<!-- The panels; which slot each one sits in is the user's arrangement (lib/layout.svelte.ts). -->
{#snippet panel(id: string)}
  {#if id === 'seat' && touch}
    <Panel title={seatTitle(actor, t('panel.seat'))} accent stretch>
      <div class="modebox small"><div class="mode">{mode}</div></div>
      <div class="label">{t('crew.station_mode')}</div>
      <ActionGrid items={modes} columns={7} />
      <div class="modeacts">
        <ActionGrid items={modeActions} columns={5} />
      </div>
      {#snippet foot()}
        <div class="cols" style:--n={3}>
          <div class="tile"><Readout id="crew_role" size="l" /></div>
          <div class="tile"><Readout id="veh_name" size="l" /></div>
          <div class="tile"><Readout id="hull" size="l" /></div>
        </div>
      {/snippet}
    </Panel>
  {:else if id === 'seat'}
    <Panel title={seatTitle(actor, t('panel.seat'))} accent stretch center>
      <div class="modebox"><div class="mode">{mode}</div></div>
      {#snippet foot()}
        <div class="cols" style:--n={3}>
          <div class="tile"><Readout id="crew_role" size="l" /></div>
          <div class="tile"><Readout id="veh_name" size="l" /></div>
          <div class="tile"><Readout id="hull" size="l" /></div>
        </div>
      {/snippet}
    </Panel>
  {:else if id === 'vitals'}
    <VitalsPanel title={t('panel.vitals')} />
    {#if touch && bar}
      <div class="fixed"><Panel title={t('panel.character_actions')}><ActionGrid items={character} columns={3} /></Panel></div>
    {/if}
  {:else if id === 'actions'}
    <Panel title={t('panel.character_actions')} stretch>
      <ActionGrid items={character} columns={3} />
    </Panel>
  {:else if id === 'location'}
    <LocationPanel />
  {:else if id === 'contract' && contract}
    <ContractPanel />
  {/if}
{/snippet}

<style>
  .small .mode { font-size: min(var(--fs-xxl), 8cqi); }
  .label { font-family: var(--font-display); font-size: var(--fs-xs); font-weight: 600; letter-spacing: 0.12em; text-transform: uppercase; color: var(--muted); }
  .modeacts { flex: 1; display: flex; flex-direction: column; justify-content: center; }
  .fixed { flex: none; display: flex; flex-direction: column; }
  .fixed > :global(.panel) { flex: none; }
  /* The mode as large as the slot allows ("QUANTUM NAVIGATION" is long). */
  .modebox { container-type: inline-size; }
  .mode {
    font-family: var(--font-display);
    font-size: min(var(--fs-hero), 12cqi);
    font-weight: 700;
    color: var(--accent);
    letter-spacing: 0.04em;
    line-height: 1;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
