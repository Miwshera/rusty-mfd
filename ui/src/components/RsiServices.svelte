<script lang="ts">
  // How RSI's services are: a lamp and a word for each. The open incidents are named beside the
  // title, on one line: they must not move the lamps.
  import { standby } from '../lib/standby.svelte';
  import { t } from '../lib/i18n/index.svelte';

  const report = $derived(standby.rsi?.report);
  const issues = $derived((report?.issues ?? []).join(' · '));
</script>

{#if standby.rsi?.show && (report || standby.rsi.failed)}
  <div class="rsi">
    <div class="lbl"><span>{t('standby.rsi')}</span>{#if issues}<span class="issues">– {issues}</span>{/if}</div>
    <ul>
      {#each report?.services ?? [] as s, i (i)}
        <li class={s.level}><i></i><span class="name">{s.name}</span><span class="level">{t(`standby.rsi.${s.level}`)}</span></li>
      {:else}
        <li class="unknown"><i></i><span class="level">{t('standby.rsi.failed')}</span></li>
      {/each}
    </ul>
  </div>
{/if}

<style>
  .rsi { flex: none; display: flex; flex-direction: column; gap: calc(var(--u) * 0.9); margin: var(--u) 0; }
  .lbl { display: flex; gap: 0.5em; white-space: nowrap; font-family: var(--font-display); font-size: var(--fs-xs); font-weight: 600; letter-spacing: 0.1em; text-transform: uppercase; color: var(--muted); }
  .issues { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; color: var(--accent-text); }
  ul { display: flex; flex-wrap: wrap; gap: calc(var(--u) * 1.2); margin: 0; padding: 0; list-style: none; }
  li {
    --lamp: var(--dim);
    display: flex;
    align-items: center;
    gap: 0.5em;
    padding: calc(var(--u) * 0.8) calc(var(--u) * 1.6);
    background: var(--raised);
    border: 1px solid var(--line);
    border-radius: calc(var(--radius) * 0.6);
  }
  li.operational { --lamp: var(--ok); }
  li.maintenance { --lamp: var(--info); }
  li.degraded { --lamp: var(--warn); }
  li.partial { --lamp: var(--danger); }
  li.major { --lamp: var(--crit); }
  i { flex: none; width: 0.7em; height: 0.7em; border-radius: 50%; background: var(--lamp); box-shadow: 0 0 0.6em color-mix(in srgb, var(--lamp) 70%, transparent); }
  .level { font-size: var(--fs-s); color: var(--muted); }
  :global([data-hand='true']) ul { flex-direction: column; gap: 6px; }
  :global([data-hand='true']) .level { margin-left: auto; }
  :global([data-hand='true']) i { box-shadow: none; }
  :global([data-tablet='true'][data-layout='portrait']) ul { flex-direction: row; flex-wrap: nowrap; }
  :global([data-tablet='true'][data-layout='portrait']) li { flex: 1; min-width: 0; }
  :global([data-tablet='true']) .rsi { margin: 0; }
  :global([data-tall='true']) .lbl { font-size: var(--fs); letter-spacing: 0.06em; }
  :global([data-tall='true']) .name { font-size: calc(var(--fs) * 1.15); }
  :global([data-tall='true']) .level { font-size: calc(var(--fs) * 1.05); }
</style>
