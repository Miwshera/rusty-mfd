<script lang="ts">
  // A button for a game action without a state of its own (radar ping, visor wipe, an emote).
  // Outlined, unlike the lamps, so pressing and showing never look alike. Holdable actions are
  // held as long as the finger stays down.
  import { actions } from '../lib/actions.svelte';
  import { press } from '../lib/press';
  import { ICONS } from '../lib/icons';

  let {
    name,
    label,
    icon,
    active = false,
    favourite = false,
    toggle = false,
  }: { name: string; label: string; icon?: string; active?: boolean; favourite?: boolean; toggle?: boolean } = $props();

  const state = $derived(actions.states[name]);
  const holdable = $derived(actions.holdable(name));
</script>

<button
  type="button"
  class={['action', state, { holdable, active, favourite, toggle }]}
  title={label}
  {@attach press({ onpress: (held) => actions.trigger(name, { holdMs: holdable ? held : undefined }) })}
>
  {#if icon && ICONS[icon]}
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d={ICONS[icon]} /></svg>
  {/if}
  <span>{label}</span>
</button>

<style>
  .action {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.45em;
    min-width: 0;
    min-height: var(--hit);
    padding: calc(var(--u) * 0.6) calc(var(--u) * 1.2);
    font-family: var(--font-display);
    font-size: var(--fs-m);
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--text);
    background: var(--panel);
    border: 1px solid color-mix(in srgb, var(--muted) 45%, var(--panel));
    border-radius: calc(var(--radius) * 0.6);
    overflow: hidden;
    touch-action: manipulation;
    user-select: none;
    -webkit-user-select: none;
    cursor: pointer;
  }
  :global([data-tall='true']) .action { padding-inline: calc(var(--u) * 0.8); }
  span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  /* Long translations take a second line instead of losing their end. */
  :global([data-tall='true']) .action span { white-space: normal; text-align: center; line-height: 1.1; }
  :global([data-tall='true']) .toggle { padding-inline: calc(var(--u) * 0.4); letter-spacing: 0.04em; }
  svg { width: 1.25em; height: 1.25em; flex: none; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  /* The current mode of a mode switch. */
  .active { color: var(--accent-text); border-color: var(--accent); background: color-mix(in srgb, var(--accent) 15%, var(--panel)); }
  /* One of several modes: shows its state, with the bar of the switches (Flags.svelte). */
  .toggle { background: var(--raised); }
  .toggle::before {
    content: '';
    position: absolute;
    left: 50%;
    bottom: 6px;
    width: min(1.6em, 30%);
    height: 3px;
    border-radius: 2px;
    transform: translateX(-50%);
    background: var(--muted);
    opacity: 0.7;
  }
  .toggle.active::before { background: var(--accent); opacity: 1; }
  /* Favourite emotes: cyan like the shields, so they stand out without looking switched on. */
  .favourite { color: #bae6fd; border-color: color-mix(in srgb, var(--info) 60%, var(--panel)); background: color-mix(in srgb, var(--info) 10%, var(--panel)); }
  .action:global([data-pressed]) {
    color: var(--accent-text);
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 28%, var(--panel));
  }
  /* Held: a cyan bar fills along the bottom while the finger stays down. */
  .holdable:global([data-pressed]) { color: var(--info); border-color: var(--info); background: color-mix(in srgb, var(--info) 14%, var(--panel)); }
  .holdable::after {
    content: '';
    position: absolute;
    left: 0;
    bottom: 0;
    height: 3px;
    width: 0;
    background: var(--info);
  }
  .holdable:global([data-pressed])::after { width: 100%; transition: width 3s linear; }
  .waiting { border-color: var(--info); color: var(--info); }
  .refused { border-color: var(--crit); color: #fecaca; background: color-mix(in srgb, var(--crit) 30%, var(--panel)); }
  /* Phones: the icon above the label, which may take two lines. */
  :global([data-phone='true']) .action { flex-direction: column; gap: 3px; padding: 3px; letter-spacing: 0; border-color: var(--line); border-radius: 8px; }
  :global([data-phone='true']) .action span { max-width: 100%; white-space: normal; text-align: center; line-height: 1.05; hyphens: auto; overflow-wrap: anywhere; }
  :global([data-phone='true']) svg { width: 17px; height: 17px; color: var(--muted); }
  :global([data-phone='true']) .toggle { padding-bottom: 12px; }
  :global([data-phone='true']) .active { border-color: var(--accent); }
  :global([data-phone='true']) .favourite { color: var(--info); border-color: var(--info); }
  :global([data-phone='true']) .waiting { border-color: var(--info); }
  :global([data-phone='true']) .refused { border-color: var(--crit); }
</style>
