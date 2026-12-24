<script lang="ts">
  // The data screen's "Data" tab: what the catalog has no single field for (location, seat,
  // contract, weapon list, quantum, game session, events), readable, plus the raw JSON to copy.
  import { telemetry } from '../lib/telemetry.svelte';
  import { lastSeen, has, t, value } from '../lib/i18n/index.svelte';
  import { distance, duration, percent } from '../lib/format';

  const snap = $derived(telemetry.snap);
  const d = $derived(snap?.data);
  const debug = $derived(d?.game?.debug);

  const yesNo = (v: boolean | undefined) => (v === undefined ? undefined : t(v ? 'data.yes' : 'data.no'));
  const num = (v: number | undefined, digits = 0) =>
    v === undefined ? undefined : v.toLocaleString(undefined, { minimumFractionDigits: digits, maximumFractionDigits: digits });
  const rate = (bps: number) => (bps >= 1_000_000 ? `${num(bps / 1_000_000, 1)} Mbit/s` : `${num(bps / 1000)} kbit/s`);
  const clock = (ms: number) => new Date(ms).toLocaleTimeString(undefined, { hour12: false });

  const FACES = ['front', 'back', 'left', 'right'] as const;
  const faces = $derived(
    (d?.vehicle?.shield_faces ?? []).map((v, i, all) => ({
      label: t(all.length === 1 ? 'data.face.bubble' : `data.face.${FACES[i] ?? 'front'}`),
      value: percent(v),
    })),
  );

  const contractLeft = $derived(
    d?.contract?.ends_at_unix_ms && snap?.game_time_ms ? (d.contract.ends_at_unix_ms - snap.game_time_ms) / 1000 : undefined,
  );

  type Row = [label: string, value: string | undefined, tone?: 'accent' | 'info' | 'ok' | 'warn'];
  const cards = $derived.by(() => {
    const ctx = snap?.context;
    const sub = snap?.sub;
    const q = d?.quantum;
    const c = d?.contract;
    const w = d?.weapons;
    const a = d?.actor;
    type Card = 'context' | 'location' | 'seat' | 'contract' | 'weapons' | 'quantum' | 'vehicle' | 'game';
    const list: { id: Card; rows: Row[] }[] = [
      {
        id: 'context',
        rows: [
          [t('data.screen'), ctx ? t(`context.${ctx.kind}`) : undefined, 'accent'],
          [t('data.vehicle_kind'), ctx?.kind === 'pilot' ? ctx.vehicle : undefined],
          [t('data.operator_mode'), value(sub?.operator_mode ?? undefined)],
          [t('data.quantum_phase'), sub?.quantum ?? undefined, 'warn'],
          [t('data.loading'), sub?.loading ?? undefined],
          [t('data.menu_open'), yesNo(sub?.menu_open)],
          [t('data.frame'), snap ? `#${num(snap.seq)}` : undefined],
        ],
      },
      {
        id: 'location',
        rows: [
          [t('data.place'), a?.location.length ? a.location.join(' › ') : undefined],
          [t('data.last_place'), a?.last_place ? `${a.last_place.name} (${lastSeen(a.last_place.age_s)})` : undefined],
          [t('data.jurisdiction'), a?.jurisdiction],
          [t('data.armistice'), yesNo(a?.armistice_zone), 'info'],
        ],
      },
      {
        id: 'seat',
        rows: [
          [t('data.seat_vehicle'), a?.seat?.vehicle],
          [t('data.seat_position'), a?.seat ? value(a.seat.position) : undefined],
          [t('data.seat_raw'), a?.seat_name || undefined],
        ],
      },
      {
        id: 'contract',
        rows: [
          [t('data.contract_title'), c?.title],
          [t('data.giver'), c?.giver],
          [t('data.objective'), c?.objective],
          [t('data.progress'), c ? `${c.completed}/${c.total}` : undefined],
          [t('data.time_left'), contractLeft !== undefined ? duration(contractLeft) : undefined],
        ],
      },
      {
        id: 'weapons',
        rows: [
          [t('data.preset'), w ? `${w.preset_name} (#${w.preset_index})` : undefined, 'accent'],
          ...(w?.groups ?? []).map(
            (g): Row => [`${g.count}×${g.size !== undefined ? ` S${g.size}` : ''}`, `${g.name} · ${g.ready}/${g.count}`],
          ),
          [t('data.countermeasures'), w?.countermeasures.length ? w.countermeasures.map((x) => `${value(x.kind)} ${x.amount}`).join(' · ') : undefined],
          [t('data.convergence'), yesNo(w?.fallback_convergence)],
        ],
      },
      {
        id: 'quantum',
        rows: [
          [t('data.state'), value(q?.state), 'warn'],
          [t('data.quantum_phase'), q?.phase ?? undefined],
          [t('data.spool'), q ? percent(q.spool) : undefined],
          [t('data.calibration'), q ? percent(q.calibration) : undefined],
          [t('data.destination'), q?.destination, 'info'],
          [t('data.eta'), q?.eta_s !== undefined ? duration(q.eta_s) : undefined],
          [t('data.remaining'), q?.remaining_m !== undefined ? distance(q.remaining_m) : undefined],
        ],
      },
      {
        id: 'vehicle',
        rows: [
          [t('data.name'), d?.vehicle?.name],
          [t('data.manufacturer'), d?.vehicle?.manufacturer],
          [t('data.class'), d?.vehicle?.class_name],
        ],
      },
      {
        id: 'game',
        rows: [
          [t('data.game_mode'), d?.game?.game_mode || undefined],
          [t('data.menu_open'), yesNo(d?.game?.menu_open)],
          [t('data.shard'), debug?.shard_name],
          [t('data.shard_id'), debug?.shard_id],
          [t('data.universe_time'), debug ? new Date(debug.universe_time_ms).toLocaleString(undefined, { hour12: false }) : undefined],
          [t('data.vram_budget'), debug?.vram_budget_mb !== undefined ? `${num(debug.vram_budget_mb / 1024, 1)} GB` : undefined],
          [
            t('data.network'),
            debug?.net_in_bps !== undefined && debug.net_out_bps !== undefined
              ? `↓ ${rate(debug.net_in_bps)} · ↑ ${rate(debug.net_out_bps)}`
              : undefined,
          ],
          [
            t('data.server_frame'),
            debug?.server_min_frame_ms !== undefined && debug.server_max_frame_ms !== undefined
              ? `${num(debug.server_min_frame_ms)}–${num(debug.server_max_frame_ms)} ms`
              : undefined,
          ],
          [t('data.hitches'), debug?.server_hitches !== undefined ? String(debug.server_hitches) : undefined],
        ],
      },
    ];
    return list;
  });

  const eventLabel = (kind: string) => {
    const key = `data.event.${kind}`;
    return has(key) ? t(key) : kind;
  };
  const eventTone = (kind: string) =>
    kind === 'ACTOR_DEAD' || kind === 'ACTOR_DOWNED' ? 'crit' : kind === 'ACTOR_ENTER_SEAT' ? 'ok' : kind === 'ACTOR_LEAVE_SEAT' ? '' : 'info';

  let copied = $state(false);
  async function copyJson() {
    if (!snap) return;
    const json = JSON.stringify({ context: snap.context, sub: snap.sub, seq: snap.seq, data: snap.data }, null, 2);
    try {
      await navigator.clipboard.writeText(json);
      copied = true;
      setTimeout(() => (copied = false), 1500);
    } catch {
      // Other devices are no secure page: no clipboard there. Offer the file instead.
      const a = document.createElement('a');
      a.href = URL.createObjectURL(new Blob([json], { type: 'application/json' }));
      a.download = `rustymfd-frame-${snap.seq}.json`;
      a.click();
      URL.revokeObjectURL(a.href);
    }
  }
</script>

<div class="view">
  <div class="head">
    <div>
      <h2>{t('data.title')}</h2>
      <p>{t('data.hint')}</p>
    </div>
    <button class="primary" onclick={copyJson} disabled={!snap}>{copied ? t('settings.copied') : t('data.copy')}</button>
  </div>

  <div class="cards">
    {#each cards as card (card.id)}
      <section class="card">
        <h3>{t(`data.${card.id}`)}</h3>
        {#if card.rows.some((r) => r[1] !== undefined)}
          <dl>
            {#each card.rows as [label, val, tone], i (i)}
              {#if val !== undefined}
                <dt>{label}</dt>
                <dd class={tone}>{val}</dd>
              {/if}
            {/each}
          </dl>
        {:else}
          <p class="none">{t('data.none')}</p>
        {/if}
        {#if card.id === 'vehicle' && faces.length}
          <div class="faces" style:--n={faces.length}>
            {#each faces as f, i (i)}
              <div class="face"><span>{f.label}</span><b>{f.value}</b></div>
            {/each}
          </div>
        {/if}
      </section>
    {/each}

    <section class="card events">
      <h3>{t('data.events')}</h3>
      {#if d?.events.length}
        <ol>
          {#each d.events as e (`${e.sequence}-${e.kind}`)}
            <li><time>{clock(e.game_time_ms)}</time><span class={eventTone(e.kind)}>{eventLabel(e.kind)}</span></li>
          {/each}
        </ol>
      {:else}
        <p class="none">{t('data.none')}</p>
      {/if}
    </section>
  </div>
</div>

<style>
  .view { display: flex; flex-direction: column; gap: calc(var(--gap) * 1.2); }
  .head { display: flex; justify-content: space-between; align-items: flex-start; gap: var(--gap); }
  h2 { margin: 0; font-family: var(--font-display); font-size: var(--fs-m); font-weight: 700; letter-spacing: 0.08em; text-transform: uppercase; }
  .head p { margin: calc(var(--u) * 0.4) 0 0; font-size: var(--fs-s); color: var(--muted); }
  button {
    flex: none;
    min-height: var(--hit);
    padding: 0 calc(var(--u) * 2.4);
    font-family: var(--font-display);
    font-size: var(--fs-m);
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--bg);
    background: var(--accent);
    border: 1px solid var(--accent);
    border-radius: calc(var(--radius) * 0.5);
    cursor: pointer;
  }
  button:disabled { opacity: 0.5; cursor: default; }
  .cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(calc(var(--fs) * 24), 1fr)); gap: var(--gap); align-items: start; }
  .card {
    min-width: 0;
    padding: calc(var(--pad) * 1.4);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius);
  }
  h3 {
    margin: 0 0 calc(var(--u) * 1.2);
    padding-bottom: calc(var(--u) * 1.2);
    border-bottom: 1px solid var(--line);
    font-family: var(--font-display);
    font-size: var(--fs-m);
    font-weight: 600;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--muted);
  }
  dl { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: calc(var(--u) * 0.9) calc(var(--u) * 2); margin: 0; }
  dt { font-family: var(--font-display); font-size: var(--fs-s); font-weight: 600; letter-spacing: 0.04em; color: var(--muted); white-space: nowrap; }
  dd { margin: 0; text-align: right; font-size: var(--fs-m); font-weight: 500; overflow-wrap: anywhere; font-variant-numeric: tabular-nums; }
  dd.accent { color: var(--accent-text); }
  dd.info { color: var(--info); }
  dd.ok { color: var(--ok); }
  dd.warn { color: var(--warn); }
  .none { margin: 0; font-size: var(--fs-s); color: var(--dim); }
  .faces { display: grid; grid-template-columns: repeat(var(--n), 1fr); gap: calc(var(--u) * 0.6); margin-top: calc(var(--u) * 1.4); }
  .face { display: flex; flex-direction: column; align-items: center; padding: calc(var(--u) * 0.8); background: var(--bg); border: 1px solid var(--line); border-radius: calc(var(--radius) * 0.5); }
  .face span { font-family: var(--font-display); font-size: var(--fs-xs); font-weight: 600; letter-spacing: 0.08em; text-transform: uppercase; color: var(--muted); }
  .face b { font-family: var(--font-display); font-size: var(--fs-l); color: var(--info); font-variant-numeric: tabular-nums; }
  ol { margin: 0; padding: 0; list-style: none; display: flex; flex-direction: column; gap: calc(var(--u) * 0.6); }
  li { display: flex; gap: calc(var(--u) * 1.6); align-items: baseline; padding-bottom: calc(var(--u) * 0.6); border-bottom: 1px solid color-mix(in srgb, var(--line) 60%, transparent); }
  time { font-family: ui-monospace, 'Cascadia Mono', monospace; font-size: var(--fs-s); color: var(--muted); }
  li span { font-family: var(--font-display); font-size: var(--fs-s); font-weight: 700; letter-spacing: 0.06em; text-transform: uppercase; }
  .ok { color: var(--ok); }
  .info { color: var(--info); }
  .crit { color: var(--crit); }
</style>
