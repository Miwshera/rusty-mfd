<script lang="ts">
  import Panel from '../components/Panel.svelte';
  import Readout from '../components/Readout.svelte';
  import ShipPanel from '../components/ShipPanel.svelte';
  import SlotGrid, { type Slot, type Tall } from '../components/SlotGrid.svelte';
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
  const modes = $derived(tr(MODES).map((m) => ({ ...m, active: m.mode === opMode, toggle: display.tall })));
  const modeActions = $derived(tr(MODE_ACTIONS[opMode ?? ''] ?? []));
  // The mode's buttons under their headings (high bars have the room).
  const modeGroups = $derived.by(() => {
    const out: { title?: MessageKey; items: typeof modeActions }[] = [];
    for (const a of modeActions) {
      const last = out[out.length - 1];
      if (last && last.title === a.group) last.items.push(a);
      else out.push({ title: a.group, items: [a] });
    }
    return out;
  });
  const character = $derived(tr(SEATED));
  const designed = $derived(
    display.tall
      ? ['seat', 'ship', 'location', 'vitals', ...(contract ? ['contract'] : []), ...(touch ? ['actions'] : [])]
      : touch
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
  // High bars: station, ship, and the rest in the last column.
  const tall = $derived<Tall>({
    columns: touch ? '1000fr 680fr 356fr 356fr' : '640fr 880fr 430fr 430fr',
    areas: [
      '1 / 1 / span 12 / span 1',
      '1 / 2 / span 12 / span 1',
      `1 / 3 / span 4 / span ${contract ? 1 : 2}`,
      `5 / 3 / span ${touch ? 5 : 8} / span 2`,
      ...(contract ? ['1 / 4 / span 4 / span 1'] : []),
      '10 / 3 / span 3 / span 2',
    ],
  });
</script>

<SlotGrid screen="crew" {designed} {slots} {panel} {tall} />

<!-- The panels; which slot each one sits in is the user's arrangement (lib/layout.svelte.ts). -->
{#snippet panel(id: string)}
  {#if id === 'seat' && display.tall}
    <Panel title={seatTitle(actor, t('panel.seat'))} accent stretch center={!touch}>
      <div class={['modebox', { small: touch }]}><div class="mode">{mode}</div></div>
      {#if touch}
        <div class="label">{t('crew.station_mode')}</div>
        <ActionGrid items={modes} columns={7} min={7} />
        <div class="modeacts groups">
          {#each modeGroups as g, i (i)}
            <div class={['group', { half: g.items.length < 3 }]}>
              {#if g.title}<div class="label">{t(g.title)}</div>{/if}
              <ActionGrid items={g.items} columns={g.items.length} large={!g.title} />
            </div>
          {/each}
        </div>
      {/if}
    </Panel>
  {:else if id === 'ship'}
    <ShipPanel />
  {:else if id === 'seat' && touch}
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
    {#if touch && bar && !display.tall}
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
  /* Two short groups share a row. */
  .groups { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); align-content: center; gap: calc(var(--u) * 1.6) var(--u); }
  .group { grid-column: 1 / -1; display: flex; flex-direction: column; gap: var(--u); min-width: 0; }
  .group.half { grid-column: span 1; }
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
