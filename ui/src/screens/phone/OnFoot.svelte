<script lang="ts">
  // On foot, and floating in space (`eva`): then the values alone, larger.
  import ActionButton from '../../components/ActionButton.svelte';
  import Flags from '../../components/Flags.svelte';
  import Panel from '../../components/Panel.svelte';
  import Readout from '../../components/Readout.svelte';
  import { actions } from '../../lib/actions.svelte';
  import { CHARACTER } from '../../lib/actionlists';
  import { emotes } from '../../lib/emotes.svelte';
  import type { MessageKey } from '../../lib/i18n/en';
  import { t } from '../../lib/i18n/index.svelte';
  import { nav } from '../../lib/nav.svelte';
  import { telemetry } from '../../lib/telemetry.svelte';
  import Contract from '../../components/Contract.svelte';
  import Location from '../../components/Location.svelte';
  import Around from './Around.svelte';
  import { display } from '../../lib/profile.svelte';
  import Meter from '../../components/Meter.svelte';
  import Controls, { type Control } from './Controls.svelte';
  import Extras from './Extras.svelte';
  import Vitals from './Vitals.svelte';

  let { eva = false }: { eva?: boolean } = $props();

  const pressure = $derived(telemetry.field('pressure'));
  const vacuum = $derived(pressure?.value !== undefined && pressure.value < 1);
  const emote = (e: string, favourite = false): Control => ({ action: { name: `emote_${e}`, label: `emote.${e}` as MessageKey }, favourite });
  const VITALS = ['health', 'oxygen', 'hunger', 'thirst'];
  const rest = $derived(emotes.rest.filter((e) => actions.has(`emote_${e}`)));
</script>

{#if !nav.more && display.wide && (eva || !actions.on)}
  <!-- Nothing to press: the values have the whole width. -->
  <div class="wall">
    {#each VITALS as id (id)}<div class="w-box w-center"><Meter {id} size="xl" /></div>{/each}
    <div class="w-box w-center"><Location big /></div>
    {#if telemetry.snap?.data.contract}<div class="w-box w-center"><Contract giver={false} full /></div>{/if}
  </div>
{:else if !nav.more && display.wide}
  <div class="w-main">
    <section class="w-vals">
      <div class="w-stack">{#each VITALS as id (id)}<div class="w-box w-fill w-center"><Meter {id} size="xl" /></div>{/each}</div>
    </section>
    <div class="w-side">
      <Controls columns={4} items={[...CHARACTER.map((action) => ({ action })), ...emotes.favourites.map((e) => emote(e, true))]} />
    </div>
  </div>
{:else if !nav.more}
  <div class="p-main">
    <section class="p-values" style:--min="120px">
      <div class={['p-fill', { eva }]}>
        {#if eva && vacuum}<span class="tag info">{t('head.vacuum')}</span>{/if}
        <Vitals />
        {#if eva}
          <div class="p-pairs p-rule">
            <Readout id="uec" label={t('location.balance')} size="l" short />
            <Readout id="ambient_radiation" size="l" />
          </div>
        {/if}
        <Around />
      </div>
    </section>
    {#if actions.on && !eva}
      <Controls items={CHARACTER.map((action) => ({ action }))} />
      <Controls items={emotes.favourites.map((e) => emote(e, true))} />
    {/if}
  </div>
{:else}
  <div class="p-more"><div class="p-cols">
    <Panel>
      <div class="cols body" style:--n={3}><Readout id="heart_rate" size="l" /><Readout id="body_temp" size="l" /><Readout id="intoxication" size="l" /></div>
    </Panel>
    <Panel title={t('panel.environment')}>
      {#snippet aside()}{#if vacuum}<span class="tag info">{t('head.vacuum')}</span>{/if}{/snippet}
      <div class="p-pairs">
        <Readout id="ext_temp" size="l" /><Readout id="gravity" size="l" />
        <Readout id="pressure" size="l" /><Readout id="ambient_radiation" size="l" />
      </div>
      <Flags ids={['breathable', 'armistice_zone']} columns={2} />
      <div class="p-rule"><Readout id="uec" label={t('location.balance')} size="l" short /></div>
    </Panel>
    <Extras />
    {#if rest.length && !eva}
      <Panel title={t('panel.emotes')}>
        <div class="emotes">{#each rest as e (e)}<ActionButton name="emote_{e}" label={t(`emote.${e}` as MessageKey)} />{/each}</div>
      </Panel>
    {/if}
  </div></div>
{/if}

<style>
  .eva { --value: clamp(32px, 12cqh, 48px); }
  /* Words like "NÜCHTERN" in a third of the width. */
  .body { --value: 23px; }
  :global([data-wide='true']) .body { --value: 18px; }
  .tag { align-self: flex-end; }
  .emotes { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; }
  .wall { --value: clamp(24px, calc(var(--h) * 0.09), 44px); height: 100%; display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); grid-template-rows: repeat(2, minmax(0, 1fr)); grid-auto-rows: auto; gap: 8px; }
  .wall > :global(:last-child:nth-child(5)) { grid-column: 1 / -1; }
</style>
