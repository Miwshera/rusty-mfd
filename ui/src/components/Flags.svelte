<script lang="ts">
  // A grid of on/off fields (power, IFCS settings, ...). Lit when on, struck when not installed.
  import { telemetry } from '../lib/telemetry.svelte';
  import { actions as game } from '../lib/actions.svelte';
  import { press } from '../lib/press';
  import type { Switch } from '../lib/actionlists';
  import { fieldLabel, fieldLongLabel, value } from '../lib/i18n/index.svelte';

  // `fill`: the tiles share the panel's height (up to a limit) instead of staying compact.
  // `stretch`: the tiles share all of it, as large touch-sized tiles.
  // `actions`: field id → game action. While game actions are on, those lamps are switches
  // (a bar along the bottom edge tells them from lamps that only show).
  let {
    ids,
    columns = 3,
    fill = false,
    stretch = false,
    actions = {},
  }: { ids: string[]; columns?: number; fill?: boolean; stretch?: boolean; actions?: Record<string, Switch> } = $props();

  // The action a press sends: a toggle, or the on or off action for the lamp's state.
  const actionFor = (s: Switch | undefined, on: boolean): string | null =>
    s === undefined ? null : typeof s === 'string' ? s : on ? s[1] : s[0];

  // Enum fields (gear, doors) light up in their "active" states and show the state as text.
  const ACTIVE_STATES = new Set(['DEPLOYED', 'DEPLOYING', 'OPENED', 'LOCKED']);
</script>

<div class={['flags', { fill, stretch }]} style:--cols={columns}>
  {#each ids as id (id)}
    {const r = $derived(telemetry.field(id))}
    {const def = $derived(telemetry.def(id))}
    {const on = $derived(r?.on ?? (r?.state !== undefined && ACTIVE_STATES.has(r.state)))}
    {const na = $derived(r !== undefined && r.on === undefined && r.state === undefined)}
    {const wanted = $derived(actionFor(actions[id], on))}
    {const act = $derived(wanted && game.has(wanted) ? wanted : null)}
    {#if act}
      <button
        type="button"
        class={['flag', 'switch', game.states[act], { on, empty: !r }]}
        title={fieldLongLabel(def, id)}
        {@attach press({ onpress: () => game.trigger(act, { watch: () => `${telemetry.field(id)?.on}|${telemetry.field(id)?.state}` }) })}
      >
        {fieldLabel(def, id)}{#if r?.state && r.on === undefined}&nbsp;<small>{value(r.text)}</small>{/if}
      </button>
    {:else}
      <div
        class={["flag", { on, na, empty: !r }]}
        title={fieldLongLabel(def, id)}
      >
        {fieldLabel(def, id)}{#if r?.state && r.on === undefined}&nbsp;<small>{value(r.text)}</small>{/if}
      </div>
    {/if}
  {/each}
</div>

<style>
  .flags {
    display: grid;
    grid-template-columns: repeat(var(--cols), minmax(0, 1fr));
    grid-auto-rows: minmax(calc(var(--fs) * 2.4), auto);
    gap: calc(var(--u) * 0.8);
  }
  :global([data-tall='true']) .flags { grid-auto-rows: minmax(var(--hit), auto); gap: var(--u); }
  .flags.fill {
    flex: 1;
    min-height: 0;
    grid-auto-rows: minmax(calc(var(--fs) * 2.2), calc(var(--fs) * 3.4));
    align-content: start;
  }
  :global([data-tall='true']) .flags.fill { flex: none; grid-auto-rows: calc(var(--fs) * 3.2); }
  .flags.stretch {
    flex: 1;
    min-height: 0;
    grid-auto-rows: minmax(calc(var(--fs) * 2.2), 1fr);
    gap: var(--u);
  }
  :global([data-tall='true']) .flags.stretch { grid-auto-rows: minmax(var(--hit), 1fr); }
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
  /* Switches: a short bar on the bottom edge, slate when off, amber when on. */
  .switch {
    position: relative;
    font: inherit;
    font-family: var(--font-display);
    font-size: var(--fs-m);
    font-weight: 600;
    letter-spacing: 0.06em;
    color: var(--text);
    border-color: color-mix(in srgb, var(--muted) 40%, var(--panel));
    cursor: pointer;
    touch-action: manipulation;
    user-select: none;
    -webkit-user-select: none;
  }
  .switch::after {
    content: '';
    position: absolute;
    left: 50%;
    bottom: max(3px, 12%);
    width: min(1.6em, 30%);
    height: 3px;
    border-radius: 2px;
    transform: translateX(-50%);
    background: var(--muted);
    opacity: 0.7;
  }
  .switch.on { color: var(--accent-text); border-color: var(--accent); }
  .switch.on::after { background: var(--accent); opacity: 1; }
  .switch:global([data-pressed]) { background: color-mix(in srgb, var(--accent) 30%, var(--panel)); border-color: var(--accent-text); }
  .switch.waiting { border-color: var(--info); box-shadow: inset 0 0 0 1px var(--info); }
  .switch.waiting::after { background: var(--info); }
  .switch.refused { border-color: var(--crit); background: color-mix(in srgb, var(--crit) 30%, var(--panel)); color: #fecaca; }
  .switch.refused::after { background: var(--crit); }
  .na { text-decoration: line-through; color: var(--dim); background: transparent; }
  .empty { color: var(--dim); border-style: dashed; background: transparent; }
  /* Phones: the state on a second line, the bar of a switch below it. */
  :global([data-phone='true']) .flags { grid-auto-rows: minmax(36px, auto); gap: 8px; }
  :global([data-phone='true']) .flag { flex-direction: column; gap: 2px; padding: 4px 5px; letter-spacing: 0.02em; line-height: 1.05; white-space: normal; hyphens: auto; overflow-wrap: anywhere; border-radius: 8px; }
  :global([data-phone='true']) .flag:not(.switch):not(.empty):not(.na):not(.on) { color: var(--text); }
  :global([data-phone='true']) small { font-size: 14px; }
  :global([data-phone='true']) .switch { min-height: 52px; padding-bottom: 12px; border-color: var(--line); }
  :global([data-phone='true']) .switch::after { bottom: 5px; width: 28px; height: 4px; }
  :global([data-phone='true']) .switch.on { border-color: var(--accent); }
  :global([data-phone='true']) .switch.waiting { border-color: var(--info); }
  :global([data-phone='true']) .switch.refused { border-color: var(--crit); }
  :global([data-phone='true']) .na { text-decoration: none; border-style: dashed; }
</style>
