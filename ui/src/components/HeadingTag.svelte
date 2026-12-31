<script lang="ts">
  // The heading as a tag beside a panel's title, while the compass gives way to the quantum drive.
  import { telemetry } from '../lib/telemetry.svelte';
  import { degrees, heading } from '../lib/format';
  import { fieldLabel, fieldLongLabel } from '../lib/i18n/index.svelte';

  const def = $derived(telemetry.def('heading'));
</script>

<span class="heading" title={fieldLongLabel(def, 'heading')}>{fieldLabel(def, 'heading')} <b>{degrees(heading(telemetry.snap))}</b></span>

<style>
  .heading { padding: 0.05em 0.6em; border: 1px solid var(--line); border-radius: calc(var(--radius) * 0.5); background: var(--raised); font-family: var(--font-display); font-size: var(--fs-m); font-weight: 600; letter-spacing: 0.06em; color: var(--muted); white-space: nowrap; }
  b { font-weight: 700; font-variant-numeric: tabular-nums; color: var(--accent-text); }
</style>
