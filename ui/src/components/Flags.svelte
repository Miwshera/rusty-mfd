<script lang="ts">
  // A grid of on/off fields (power, IFCS settings, ...). Lit when on, struck when not installed.
  import { telemetry } from '../lib/telemetry.svelte';
  import { fieldLabel, fieldLongLabel, value } from '../lib/i18n/index.svelte';

  let { ids, columns = 3 }: { ids: string[]; columns?: number } = $props();

  // Enum fields (gear, doors) light up in their "active" states and show the state as text.
  const ACTIVE_STATES = new Set(['DEPLOYED', 'DEPLOYING', 'OPENED', 'LOCKED']);
</script>

<div class="flags" style:--cols={columns}>
  {#each ids as id (id)}
    {const r = $derived(telemetry.field(id))}
    {const def = $derived(telemetry.def(id))}
    {const on = $derived(r?.on ?? (r?.state !== undefined && ACTIVE_STATES.has(r.state)))}
    {const na = $derived(r !== undefined && r.on === undefined && r.state === undefined)}
    <div
      class={["flag", { on, na, empty: !r }]}
      title={fieldLongLabel(def, id)}
    >
      {fieldLabel(def, id)}{#if r?.state && r.on === undefined}&nbsp;<small>{value(r.text)}</small>{/if}
    </div>
  {/each}
</div>

<style>
  .flags {
    display: grid;
    grid-template-columns: repeat(var(--cols), minmax(0, 1fr));
    gap: calc(var(--u) * 0.8);
  }
  .flag {
    font-size: var(--fs-xs);
    letter-spacing: 0.06em;
    text-align: center;
    padding: calc(var(--u) * 0.7) calc(var(--u) * 0.5);
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.6);
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .on {
    color: var(--bg);
    background: var(--accent);
    border-color: var(--accent);
    font-weight: 600;
  }
  small { font-weight: 400; opacity: 0.8; }
  .na { text-decoration: line-through; color: var(--dim); }
  .empty { color: var(--dim); border-style: dashed; }
</style>
