<script lang="ts">
  // What every second page ends with: the ship's warnings, the vitals, place and contract.
  import Annunciators from '../../components/Annunciators.svelte';
  import Contract from '../../components/Contract.svelte';
  import Location from '../../components/Location.svelte';
  import Panel from '../../components/Panel.svelte';
  import { duration } from '../../lib/format';
  import { telemetry } from '../../lib/telemetry.svelte';
  import { t } from '../../lib/i18n/index.svelte';
  import Vitals from './Vitals.svelte';

  let { warnings = false, vitals = false }: { warnings?: boolean; vitals?: boolean } = $props();
  const snap = $derived(telemetry.snap);
  const c = $derived(snap?.data.contract);
  const left = $derived(c?.ends_at_unix_ms && snap?.game_time_ms ? (c.ends_at_unix_ms - snap.game_time_ms) / 1000 : undefined);
</script>

{#if warnings && snap?.data.present.vehicle}<Panel title={t('annunciator.title')}><Annunciators title={false} /></Panel>{/if}
{#if vitals}<Panel title={t('panel.vitals')}><Vitals /></Panel>{/if}
<Panel title={t('panel.location')}><Location big /></Panel>
{#if c}
  <Panel title={t('panel.contract')}>
    {#snippet aside()}{#if left !== undefined}<span class={['tag', { crit: left < 300 }]}>{t('contract.left', { time: duration(left) })}</span>{/if}{/snippet}
    <Contract full giver={false} />
  </Panel>
{/if}
