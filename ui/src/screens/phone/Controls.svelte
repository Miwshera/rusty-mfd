<script lang="ts" module>
  import type { ActionDef } from '../../lib/actionlists';

  export type Control =
    /** A lamp of the catalog that is a switch. */
    | { lamp: string }
    /** A button without a state. */
    | { action: ActionDef; favourite?: boolean }
    /** Steps through modes and shows the current one. */
    | { cycle: string; label: string; text: string; watch: () => unknown };
</script>

<script lang="ts">
  // The buttons of a page. Every one keeps its place: what the game does not offer right now
  // stays as a dashed tile. Without game actions only the lamps remain, to read.
  import ActionButton from '../../components/ActionButton.svelte';
  import Flags from '../../components/Flags.svelte';
  import type { Snippet } from 'svelte';
  import { actions } from '../../lib/actions.svelte';
  import { SWITCHES } from '../../lib/actionlists';
  import { press } from '../../lib/press';
  import { t } from '../../lib/i18n/index.svelte';

  /** `lead`: a wide first control, with the room that is left in its row. */
  let { items, columns = 3, lead }: { items: Control[]; columns?: 2 | 3 | 4; lead?: Snippet } = $props();

  const shown = $derived(actions.on ? items : items.filter((c) => !('action' in c)));
  // The nine lamps that remain without game actions fill three columns better than four.
  const cols = $derived(columns === 4 && !lead && shown.length === 9 ? 3 : columns);
  // Six tracks, so that a last row of two fills the width as well.
  const tracks = $derived(cols === 4 ? 4 : 6);
  const span = (i: number) => {
    if (cols === 4) return 1;
    const rest = shown.length % cols;
    return i >= shown.length - rest && rest === cols - 1 ? 6 / rest : 6 / cols;
  };
  const leadSpan = $derived(cols === 4 && shown.length % 4 ? 4 - (shown.length % 4) : tracks);
</script>

{#if shown.length || lead}
  <div class={['controls', { headed: lead && leadSpan === tracks }]} style:--tracks={tracks}>
    {#if lead}<div class="slot" style:grid-column="span {leadSpan}">{@render lead()}</div>{/if}
    {#each shown as c, i ('lamp' in c ? c.lamp : 'action' in c ? c.action.name : c.cycle)}
      <div class="slot" style:grid-column="span {span(i)}">
        {#if 'lamp' in c}<Flags ids={[c.lamp]} columns={1} actions={SWITCHES} />
        {:else if 'action' in c}
          {#if actions.has(c.action.name)}<ActionButton name={c.action.name} label={t(c.action.label)} icon={c.action.icon} favourite={c.favourite} />
          {:else}<div class="tile missing">{t(c.action.label)}</div>{/if}
        {:else if actions.has(c.cycle)}
          <button type="button" class={['tile', 'cycle', actions.states[c.cycle]]} {@attach press({ onpress: () => actions.trigger(c.cycle, { watch: c.watch }) })}>
            <span>{c.label}</span><span class="text">{c.text}</span>
          </button>
        {:else}<div class="tile"><span>{c.label}</span><span class="text">{c.text}</span></div>{/if}
      </div>
    {/each}
  </div>
{/if}

<style>
  .controls { display: grid; grid-template-columns: repeat(var(--tracks), minmax(0, 1fr)); grid-auto-rows: minmax(var(--ctl), auto); gap: 8px; }
  :global([data-wide='true']) .headed { grid-template-rows: minmax(52px, 88px); }
  .slot { display: grid; min-width: 0; }
  .slot :global(.flags) { grid-auto-rows: 1fr; }
  .tile {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
    min-width: 0;
    padding: 4px 6px;
    font-family: var(--font-display);
    font-size: 15px;
    font-weight: 600;
    line-height: 1.05;
    letter-spacing: 0.02em;
    text-align: center;
    text-transform: uppercase;
    color: var(--text);
    background: var(--raised);
    border: 1px solid var(--line);
    border-radius: 8px;
    hyphens: auto;
    overflow-wrap: anywhere;
  }
  .text { font-size: 14px; }
  .missing { color: var(--dim); background: none; border-style: dashed; }
  .cycle { padding-bottom: 12px; color: var(--accent-text); border-color: var(--accent); cursor: pointer; touch-action: manipulation; user-select: none; -webkit-user-select: none; }
  .cycle::after { content: ''; position: absolute; left: 50%; bottom: 5px; width: 28px; height: 4px; border-radius: 2px; transform: translateX(-50%); background: var(--accent); }
  .cycle:global([data-pressed]) { background: color-mix(in srgb, var(--accent) 30%, var(--panel)); }
  .waiting { color: var(--info); border-color: var(--info); }
  .waiting::after { background: var(--info); }
  .refused { color: #fecaca; border-color: var(--crit); background: color-mix(in srgb, var(--crit) 30%, var(--panel)); }
  .refused::after { background: var(--crit); }
</style>
