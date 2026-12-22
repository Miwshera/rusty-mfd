<script lang="ts">
  // A grid of on/off fields (power, IFCS settings, ...). Lit when on, struck when not installed.
  import { telemetry } from '../lib/telemetry.svelte';
  import { fieldLabel, fieldLongLabel, value } from '../lib/i18n/index.svelte';

  // `fill`: the tiles share the panel's height (up to a limit) instead of staying compact.
  // `stretch`: the tiles share all of it, as large touch-sized tiles.
  let {
    ids,
    columns = 3,
    fill = false,
    stretch = false,
  }: { ids: string[]; columns?: number; fill?: boolean; stretch?: boolean } = $props();

  // Enum fields (gear, doors) light up in their "active" states and show the state as text.
  const ACTIVE_STATES = new Set(['DEPLOYED', 'DEPLOYING', 'OPENED', 'LOCKED']);
</script>

<div class={['flags', { fill, stretch }]} style:--cols={columns}>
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
    grid-auto-rows: minmax(calc(var(--fs) * 2.4), auto);
    gap: calc(var(--u) * 0.8);
  }
  .flags.fill {
    flex: 1;
    min-height: 0;
    grid-auto-rows: minmax(calc(var(--fs) * 2.2), calc(var(--fs) * 3.4));
    align-content: start;
  }
  .flags.stretch {
    flex: 1;
    min-height: 0;
    grid-auto-rows: minmax(calc(var(--fs) * 2.2), 1fr);
    gap: var(--u);
  }
  /* Large tiles: a state ("LOCKED") may go to a second line rather than out of the tile. */
  .stretch .flag { flex-wrap: wrap; align-content: center; column-gap: 0.3em; white-space: normal; line-height: 1.15; }
  .flag {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.3em;
    font-family: var(--font-display);
    font-size: var(--fs-m);
    font-weight: 600;
    letter-spacing: 0.06em;
    text-align: center;
    padding: 0 calc(var(--u) * 0.5);
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.6);
    background: var(--raised);
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    transition: background 100ms ease-out, color 100ms ease-out;
  }
  /* On: lit, but calmer than a solid block, so speed and shields stay the eye-catchers. */
  .on {
    color: var(--accent-text);
    background: color-mix(in srgb, var(--accent) 15%, var(--panel));
    border-color: color-mix(in srgb, var(--accent) 55%, var(--panel));
  }
  small { font-size: 0.8em; font-weight: 500; opacity: 0.85; }
  .na { text-decoration: line-through; color: var(--dim); background: transparent; }
  .empty { color: var(--dim); border-style: dashed; background: transparent; }
</style>
