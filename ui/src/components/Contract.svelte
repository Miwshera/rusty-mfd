<script lang="ts">
  // The tracked contract (the game sends only that one). `full`: a panel of its own, with the
  // giver, the whole objective and the progress; otherwise a compact two-line summary.
  import { telemetry } from '../lib/telemetry.svelte';
  import { duration } from '../lib/format';
  import { t } from '../lib/i18n/index.svelte';

  // `giver`: false when the panel shows the giver in its head.
  // `line`: everything in one row, for the navigation panel of high bars.
  let { full = false, giver = true, line = false }: { full?: boolean; giver?: boolean; line?: boolean } = $props();

  const c = $derived(telemetry.snap?.data.contract);
  const gameNow = $derived(telemetry.snap?.game_time_ms);
  const left = $derived(c?.ends_at_unix_ms && gameNow ? (c.ends_at_unix_ms - gameNow) / 1000 : undefined);
  const done = $derived(c && c.total ? Math.min(1, c.completed / c.total) : 0);
</script>

{#if c && line}
  <div class="line">
    <span class="cap">{t('panel.contract')}</span>
    <span class="title">{c.title}</span>
    <span class="what">{c.objective ?? ''}</span>
    {#if c.total}
      <span class="num">{c.completed}/{c.total}</span>
      <div class="track"><div class="fill" style:width="{done * 100}%"></div></div>
    {/if}
    {#if left !== undefined}<span class={['left', { late: left < 300 }]}>{duration(left)}</span>{/if}
  </div>
{:else if c && full}
  <div class="contract full">
    {#if giver && c.giver}<div class="giver">{c.giver}</div>{/if}
    <div class="title">{c.title}</div>
    {#if c.objective}<div class="obj"><span class="dot"></span><span>{c.objective}</span></div>{/if}
    <div class="end">
      {#if c.total}
        <div class="progress">
          <span class="meta"
            >{t('contract.objectives', { done: c.completed, total: c.total })}<span class="pct">{Math.round(done * 100)}%</span></span
          >
          <div class="track"><div class="fill" style:width="{done * 100}%"></div></div>
        </div>
      {/if}
      {#if left !== undefined}<span class={['left', 'big', { late: left < 300 }]}>{t('contract.left', { time: duration(left) })}</span>{/if}
    </div>
  </div>
{:else if c}
  <div class="contract">
    <div class="row">
      <span class="title">{c.title}</span>
      {#if left !== undefined}<span class={['left', { late: left < 300 }]}>{t('contract.left', { time: duration(left) })}</span>{/if}
    </div>
    <div class="row">
      {#if c.objective}<span class="obj">{c.objective}</span>{:else}<span></span>{/if}
      {#if c.total}<span class="meta">{t('contract.objectives', { done: c.completed, total: c.total })}</span>{/if}
    </div>
  </div>
{:else}
  <div class="none">{t('contract.none')}</div>
{/if}

<style>
  .contract { display: flex; flex-direction: column; gap: calc(var(--u) * 0.8); min-width: 0; }
  .row { display: flex; justify-content: space-between; align-items: baseline; gap: calc(var(--u) * 1.5); min-width: 0; }
  .title { font-size: var(--fs-l); font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; min-width: 0; }
  .obj { font-size: var(--fs-m); color: var(--muted); display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; min-width: 0; }
  .left { flex: none; font-family: var(--font-display); font-size: var(--fs-m); font-weight: 600; color: var(--accent); white-space: nowrap; }
  .meta { flex: none; font-family: var(--font-display); font-size: var(--fs-s); font-weight: 600; letter-spacing: 0.04em; color: var(--muted); white-space: nowrap; }
  .late { color: var(--crit); }
  .none { color: var(--dim); font-size: var(--fs-m); }

  .full { flex: 1; gap: var(--u); }
  .full .giver { font-family: var(--font-display); font-size: var(--fs-s); font-weight: 600; letter-spacing: 0.08em; text-transform: uppercase; color: var(--muted); }
  .full .title { font-size: var(--fs-xl); line-height: 1.15; white-space: normal; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; }
  .full .obj {
    display: flex;
    gap: 0.6em;
    align-items: baseline;
    margin-top: var(--u);
    padding: calc(var(--u) * 1.2) calc(var(--u) * 1.5);
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.6);
    background: var(--raised);
    color: var(--text);
    font-size: var(--fs-l);
    line-height: 1.3;
  }
  .full .obj span:last-child { display: -webkit-box; -webkit-line-clamp: 4; line-clamp: 4; -webkit-box-orient: vertical; overflow: hidden; }
  .dot { flex: none; width: 0.55em; height: 0.55em; border-radius: 50%; background: var(--accent); transform: translateY(-0.1em); }
  .end { margin-top: auto; display: flex; align-items: flex-end; justify-content: space-between; gap: calc(var(--u) * 2); }
  .progress { flex: 1; display: flex; flex-direction: column; gap: calc(var(--u) * 0.6); min-width: 0; }
  .progress .meta { display: flex; justify-content: space-between; }
  .pct { color: var(--ok); }
  .track { height: var(--bar); background: var(--track); border-radius: calc(var(--bar) / 2); overflow: hidden; }
  .fill { height: 100%; background: var(--ok); border-radius: inherit; }
  .big { font-size: var(--fs-xl); line-height: 1; }

  .line {
    display: flex;
    align-items: center;
    gap: var(--u);
    min-width: 0;
    padding: calc(var(--u) * 0.7) calc(var(--u) * 1.6);
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.6);
  }
  .line .cap, .line .num { flex: none; font-family: var(--font-display); font-size: var(--fs-s); font-weight: 600; letter-spacing: 0.06em; text-transform: uppercase; color: var(--muted); }
  .line .num { color: var(--info); font-variant-numeric: tabular-nums; }
  .line .title { flex: 0 1 auto; font-size: var(--fs-m); }
  .line .what { flex: 1 1 0; min-width: 0; font-size: var(--fs-m); color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .line .track { flex: 0 0 calc(var(--fs) * 4); }
  .line .left { font-variant-numeric: tabular-nums; color: var(--muted); }
  .line .left.late { color: var(--crit); }

  /* High bars: the contract shares a column with other panels, its time stands in the head. */
  :global(:is([data-tall='true'], [data-hand='true'])) .fill { background: var(--info); }
  :global(:is([data-tall='true'], [data-hand='true'])) .full .title { font-size: calc(var(--fs) * 1.15); }
  :global(:is([data-tall='true'], [data-hand='true'])) .full .obj { margin: 0; padding: 0; border: 0; background: none; color: var(--muted); font-size: var(--fs-m); }
  :global(:is([data-tall='true'], [data-hand='true'])) .full .obj .dot { display: none; }
  :global(:is([data-tall='true'], [data-hand='true'])) .full .obj span:last-child { -webkit-line-clamp: 2; line-clamp: 2; }
  :global(:is([data-tall='true'], [data-hand='true'])) .full .big { display: none; }
  :global(:is([data-tall='true'], [data-hand='true'])) .full .meta { color: var(--info); }
  :global(:is([data-tall='true'], [data-hand='true'])) .full .pct { color: inherit; }
  /* A low place on a high bar: one line of title, the count beside its bar. */
  @container slot (max-height: 170px) {
    :global([data-tall='true']) .full { gap: calc(var(--u) * 0.6); }
    :global([data-tall='true']) .full .title { -webkit-line-clamp: 1; line-clamp: 1; }
    :global([data-tall='true']) .progress { flex-direction: row-reverse; align-items: center; gap: calc(var(--u) * 1.5); }
    :global([data-tall='true']) .progress .track { flex: 1; }
    :global([data-tall='true']) .pct { display: none; }
  }
  @container slot (max-height: 155px) {
    :global([data-tall='true']) .full .obj span:last-child { -webkit-line-clamp: 1; line-clamp: 1; }
  }
  :global([data-hand='true']) .full { gap: 6px; }
  :global([data-hand='true']) .full .title { font-size: 17px; }
  /* Tablets: the count beside its bar. */
  :global([data-tablet='true']) .full { gap: calc(var(--px) * 4); }
  :global([data-tablet='true']) .full .title { font-size: calc(var(--fs) * 1.1); -webkit-line-clamp: 1; line-clamp: 1; }
  :global([data-tablet='true']) .full .obj span:last-child { -webkit-line-clamp: 1; line-clamp: 1; }
  :global([data-tablet='true']) .progress { flex-direction: row-reverse; align-items: center; gap: calc(var(--px) * 10); }
  :global([data-tablet='true']) .progress .track { flex: 1; }
  :global([data-tablet='true']) .pct { display: none; }
  @container slot (min-height: 150px) {
    :global([data-tablet='true']) .full { gap: calc(var(--px) * 9); }
    :global([data-tablet='true']) .full .title { font-size: calc(var(--fs) * 1.3); -webkit-line-clamp: 2; line-clamp: 2; }
    :global([data-tablet='true']) .full .obj { font-size: calc(var(--fs) * 1.1); }
    :global([data-tablet='true']) .full .obj span:last-child { -webkit-line-clamp: 3; line-clamp: 3; }
  }
</style>
