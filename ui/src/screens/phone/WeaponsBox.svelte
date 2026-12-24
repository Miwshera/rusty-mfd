<script lang="ts">
  // All weapons with their settings as switches, on the second page.
  import Panel from '../../components/Panel.svelte';
  import Weapons from '../../components/Weapons.svelte';
  import WeaponsHead from '../../components/WeaponsHead.svelte';
  import { WEAPON_SWITCHES } from '../../lib/actionlists';
  import { hasWeapons } from '../../lib/format';
  import { t } from '../../lib/i18n/index.svelte';
  import { telemetry } from '../../lib/telemetry.svelte';
  import Controls from './Controls.svelte';

  let { countermeasures = false }: { countermeasures?: boolean } = $props();
  const settings = Object.keys(WEAPON_SWITCHES);
  const known = $derived(settings.some((id) => telemetry.field(id) !== undefined));
</script>

{#if hasWeapons(telemetry.snap)}
  <Panel title={t('panel.weapons')}>
    {#snippet aside()}<WeaponsHead />{/snippet}
    <Weapons max={20} head={false} boxed {countermeasures} />
    {#if known}<Controls items={settings.map((lamp) => ({ lamp }))} />{/if}
  </Panel>
{/if}
