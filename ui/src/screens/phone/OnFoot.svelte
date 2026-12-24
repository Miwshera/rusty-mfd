<script lang="ts">
  // On foot, and floating in space (`eva`): then the values alone, larger.
  import ActionButton from '../../components/ActionButton.svelte';
  import Flags from '../../components/Flags.svelte';
  import Panel from '../../components/Panel.svelte';
  import Readout from '../../components/Readout.svelte';
  import { actions } from '../../lib/actions.svelte';
  import { CHARACTER, EMOTES, EMOTE_FAVOURITES } from '../../lib/actionlists';
  import type { MessageKey } from '../../lib/i18n/en';
  import { t } from '../../lib/i18n/index.svelte';
  import { nav } from '../../lib/nav.svelte';
  import { telemetry } from '../../lib/telemetry.svelte';
  import Around from './Around.svelte';
  import Controls, { type Control } from './Controls.svelte';
  import Extras from './Extras.svelte';
  import Vitals from './Vitals.svelte';

  let { eva = false }: { eva?: boolean } = $props();

  const pressure = $derived(telemetry.field('pressure'));
  const vacuum = $derived(pressure?.value !== undefined && pressure.value < 1);
  const emote = (e: string, favourite = false): Control => ({ action: { name: `emote_${e}`, label: `emote.${e}` as MessageKey }, favourite });
  const rest = $derived(EMOTES.filter((e) => !EMOTE_FAVOURITES.includes(e) && actions.has(`emote_${e}`)));
</script>

{#if !nav.more}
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
      <Controls items={EMOTE_FAVOURITES.map((e) => emote(e, true))} />
    {/if}
  </div>
{:else}
  <div class="p-more">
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
  </div>
{/if}

<style>
  .eva { --value: clamp(32px, 12cqh, 48px); }
  /* Words like "NÜCHTERN" in a third of the width. */
  .body { --value: 23px; }
  .tag { align-self: flex-end; }
  .emotes { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; }
</style>
