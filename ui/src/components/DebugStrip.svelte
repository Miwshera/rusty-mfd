<script lang="ts">
  // One slim line of debug statistics across the screen, most important first. What does not
  // fit wraps onto a second line, which is cut off: the strip drops values from the end whole.
  import { telemetry } from '../lib/telemetry.svelte';
  import { fieldLabel, t } from '../lib/i18n/index.svelte';
  import type { Level } from '../lib/types';

  type Item = { key: string; label: string; text: string; level?: Level };

  const extra = $derived(telemetry.snap?.data.game?.debug);

  const num = (v: number | undefined, digits = 0) =>
    v === undefined ? undefined : v.toLocaleString(undefined, { minimumFractionDigits: digits, maximumFractionDigits: digits });
  const gb = (mb: number) => (mb / 1024).toLocaleString(undefined, { minimumFractionDigits: 1, maximumFractionDigits: 1 });
  const rate = (bps: number) => (bps >= 1_000_000 ? `${num(bps / 1_000_000, 1)} Mbit/s` : `${num(bps / 1000)} kbit/s`);

  /** A catalog field, labelled as everywhere else; its number alone where the label says the unit. */
  function field(id: string, plain = false): Item | null {
    const r = telemetry.field(id);
    if (!r) return null;
    const text = plain && r.value !== undefined ? (num(r.value) ?? r.text) : r.text;
    return { key: id, label: fieldLabel(telemetry.def(id), id), text, level: r.level };
  }

  const items = $derived.by(() => {
    const list: (Item | null)[] = [];
    list.push(field('fps', true), field('frame_ms'), field('server_fps', true), field('ping'), field('packet_loss'));
    list.push(field('gpu_ms'), field('main_ms'), field('render_ms'));
    const vram = telemetry.field('vram');
    if (vram)
      list.push({
        key: 'vram',
        label: fieldLabel(telemetry.def('vram'), 'vram'),
        text: vram.value !== undefined && extra?.vram_budget_mb ? `${gb(vram.value)} / ${gb(extra.vram_budget_mb)} GB` : vram.text,
        level: vram.level,
      });
    if (extra?.net_in_bps !== undefined && extra.net_out_bps !== undefined)
      list.push({ key: 'net', label: t('debug.net'), text: `↓ ${rate(extra.net_in_bps)}  ↑ ${rate(extra.net_out_bps)}` });
    if (extra?.server_min_frame_ms !== undefined && extra.server_max_frame_ms !== undefined)
      list.push({
        key: 'srv_frame',
        label: t('debug.server_frame'),
        text: `${num(extra.server_min_frame_ms)}–${num(extra.server_max_frame_ms)} ms`,
      });
    if (extra?.server_hitches !== undefined)
      list.push({ key: 'hitches', label: t('debug.hitches'), text: String(extra.server_hitches), level: extra.server_hitches > 0 ? 'warning' : undefined });
    // The game names a shard only now and then; until it has, its id stands in.
    const shard = extra?.shard_name ?? extra?.shard_id;
    if (shard) list.push({ key: 'shard', label: t('debug.shard'), text: shard });
    return list.filter((i): i is Item => i !== null);
  });
</script>

<div class="strip">
  {#each items as i (i.key)}
    <span class={['item', i.level]}><span class="k">{i.label}</span><span class="v">{i.text}</span></span>
  {:else}
    <span class="none">{t('debug.none')}</span>
  {/each}
</div>

<style>
  .strip {
    --size: calc(var(--fs-s) + 2px);
    --line-h: calc(var(--size) * 2);
    flex: none;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    column-gap: calc(var(--u) * 3);
    height: var(--line-h);
    overflow: hidden;
    padding: 0 calc(var(--u) * 1.6);
    background: var(--panel);
    /* The wide font, not bold: the condensed one closes up at this size. */
    font-family: var(--font-body);
    font-size: var(--size);
    white-space: nowrap;
  }
  .item { display: inline-flex; align-items: baseline; gap: calc(var(--u) * 0.7); height: var(--line-h); line-height: var(--line-h); }
  .k { color: var(--muted); font-size: 0.88em; font-weight: 400; letter-spacing: 0.04em; }
  .v { color: var(--text); font-weight: 500; font-variant-numeric: tabular-nums; }
  .warning .v { color: var(--warn); }
  .danger .v { color: var(--danger); }
  .critical .v { color: var(--crit); }
  .none { color: var(--dim); line-height: var(--line-h); }
</style>
