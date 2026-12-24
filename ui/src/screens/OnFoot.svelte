<script lang="ts">
  import Panel from '../components/Panel.svelte';
  import Readout from '../components/Readout.svelte';
  import Flags from '../components/Flags.svelte';
  import SlotGrid, { type Slot } from '../components/SlotGrid.svelte';
  import VitalsPanel from '../components/VitalsPanel.svelte';
  import LocationPanel from '../components/LocationPanel.svelte';
  import ContractPanel from '../components/ContractPanel.svelte';
  import { telemetry } from '../lib/telemetry.svelte';
  import { t } from '../lib/i18n/index.svelte';
  import EmotesPanel from '../components/EmotesPanel.svelte';
  import EnvLocPanel from '../components/EnvLocPanel.svelte';
  import LocationStrip from '../components/LocationStrip.svelte';
  import ActionGrid from '../components/ActionGrid.svelte';
  import { actions } from '../lib/actions.svelte';
  import { CHARACTER } from '../lib/actionlists';
  import { display } from '../lib/profile.svelte';

  let { eva = false }: { eva?: boolean } = $props();

  const contract = $derived(telemetry.snap?.data.contract);
  // Game actions on: vitals beside the character's buttons and a compact environment panel,
  // the emotes below. The bar stacks them in two columns. Off: the screen as before.
  const touch = $derived(actions.on && !eva);
  const bar = $derived(display.layout === 'bar');
  const designed = $derived(
    touch
      ? bar
        ? ['vitals', 'emotes']
        : ['vitals', 'actions', 'emotes']
      : ['vitals', 'environment', 'location', ...(contract ? ['contract'] : [])],
  );
  // Monitors: vitals and environment on top, location and contract below.
  const slots = $derived<Slot[]>(
    touch
      ? bar
        ? [{ wide: 6, bar: 1 }, { wide: 6, bar: display.tall ? 1.95 : 2.1 }]
        : [
            // Top three fifths, the compact emotes the rest.
            { wide: 6, rows: 3, portrait: 2, bar: 1 },
            { wide: 6, rows: 3, portrait: 2, bar: 1 },
            { wide: 12, rows: 2, portrait: 2, bar: 2 },
          ]
      : [
          { wide: 7, portrait: 2, bar: 1.6 },
          { wide: 5, portrait: 1, bar: 1.2 },
          { wide: contract ? 6 : 12, portrait: 1, bar: 1.2 },
          { wide: 6, portrait: 2, bar: 1 },
        ],
  );
  const character = $derived(CHARACTER.map((a) => ({ ...a, label: t(a.label) })));
  // No pressure means vacuum: worth a word in the head.
  const pressure = $derived(telemetry.field('pressure'));
  const vacuum = $derived(pressure?.value !== undefined && pressure.value < 1);
</script>

<SlotGrid screen="on_foot" {designed} {slots} {panel} />

<!-- The panels; which slot each one sits in is the user's arrangement (lib/layout.svelte.ts). -->
{#snippet panel(id: string)}
  {#if id === 'vitals'}
    <VitalsPanel title={t(eva ? 'panel.eva_vitals' : 'panel.vitals')} full accent />
    {#if touch && bar}<div class="fixed"><EnvLocPanel location={false} /></div>{/if}
  {:else if id === 'actions'}
    <!-- The character's buttons over a compact environment and location panel. -->
    <div class="fixed">
      <Panel title={t('panel.character_actions')}>
        <ActionGrid items={character} columns={5} />
      </Panel>
    </div>
    <EnvLocPanel />
  {:else if id === 'emotes'}
    {#if bar}
      <div class="fixed">
        <Panel title={t('panel.character_actions')}>
          <ActionGrid items={character} columns={5} />
        </Panel>
      </div>
    {/if}
    <EmotesPanel columns={display.layout === 'portrait' || display.layout === 'standard' ? 4 : 7} />
    {#if bar}<div class="fixed"><LocationStrip /></div>{/if}
  {:else if id === 'environment'}
    <Panel title={t('panel.environment')} stretch center>
      {#snippet aside()}
        {#if vacuum}<span class="tag info">{t('head.vacuum')}</span>{/if}
      {/snippet}
      <div class="cols env">
        <div class="tile"><Readout id="ext_temp" size="l" /></div>
        <div class="tile"><Readout id="gravity" size="l" /></div>
        <div class="tile"><Readout id="pressure" size="l" /></div>
        <div class="tile"><Readout id="ambient_radiation" size="l" /></div>
      </div>
      {#snippet foot()}
        <Flags ids={['breathable', 'armistice_zone']} columns={2} />
      {/snippet}
    </Panel>
  {:else if id === 'location'}
    <LocationPanel balance />
  {:else if id === 'contract' && contract}
    <ContractPanel />
  {/if}
{/snippet}

<style>
  .env { gap: var(--u); }
  /* Stacked under a panel that takes the height. */
  .fixed { flex: none; display: flex; flex-direction: column; }
  .fixed > :global(.panel) { flex: none; }
</style>
