<script lang="ts">
  // The game screens on a tablet: what the touch bar shows, in columns, all of it on one page.
  // `layouts` says where the panels stand, upright and on its side; the snippets below draw them.
  import './tablet.css';
  import ActionGrid from '../../components/ActionGrid.svelte';
  import Annunciators from '../../components/Annunciators.svelte';
  import ClockPanel from '../../components/ClockPanel.svelte';
  import Compass from '../../components/Compass.svelte';
  import ContractPanel from '../../components/ContractPanel.svelte';
  import EmotesPanel from '../../components/EmotesPanel.svelte';
  import Flags from '../../components/Flags.svelte';
  import Location from '../../components/Location.svelte';
  import Meter from '../../components/Meter.svelte';
  import Panel from '../../components/Panel.svelte';
  import QuantumBar from '../../components/QuantumBar.svelte';
  import Readout from '../../components/Readout.svelte';
  import RsiServices from '../../components/RsiServices.svelte';
  import ShieldFaces from '../../components/ShieldFaces.svelte';
  import StandbyLink from '../../components/StandbyLink.svelte';
  import Tap from '../../components/Tap.svelte';
  import VerticalSpeed from '../../components/VerticalSpeed.svelte';
  import VitalsPanel from '../../components/VitalsPanel.svelte';
  import WeatherPanel from '../../components/WeatherPanel.svelte';
  import Weapons from '../../components/Weapons.svelte';
  import WeaponsHead from '../../components/WeaponsHead.svelte';
  import { actions } from '../../lib/actions.svelte';
  import { CHARACTER, MODES, MODE_ACTIONS, SEATED, SHIP, VEHICLE, WEAPON_SWITCHES, type ActionDef } from '../../lib/actionlists';
  import { hasWeapons, seatTitle } from '../../lib/format';
  import { fieldLabel, t, value } from '../../lib/i18n/index.svelte';
  import type { MessageKey } from '../../lib/i18n/en';
  import type { ArrangeableScreen } from '../../lib/layout.svelte';
  import { display } from '../../lib/profile.svelte';
  import { standby } from '../../lib/standby.svelte';
  import { telemetry } from '../../lib/telemetry.svelte';
  import Controls, { type Control } from '../phone/Controls.svelte';
  import TabletGrid from './TabletGrid.svelte';
  import { alertCol, col, row, type Node, type Size } from './tree';

  let { screen, eva = false }: { screen: ArrangeableScreen; eva?: boolean } = $props();

  const snap = $derived(telemetry.snap);
  const actor = $derived(snap?.data.actor);
  const vehicle = $derived(snap?.data.present.vehicle ? snap.data.vehicle : undefined);
  const ship = $derived(snap?.context.kind === 'pilot' && snap.context.vehicle === 'ship');
  const armed = $derived(hasWeapons(snap));
  const groups = $derived(snap?.data.weapons?.groups.length ?? 0);
  const contract = $derived(!!snap?.data.contract);
  const opMode = $derived(snap?.sub.operator_mode);
  const tr = <T extends { label: MessageKey }>(list: T[]) => list.map((a) => ({ ...a, label: t(a.label) }));

  $effect(() => {
    if (screen === 'offline' && telemetry.link === 'open') return standby.watch();
  });

  // Pilot
  const master = () => telemetry.field('master_mode')?.text;
  const seat = () => telemetry.snap?.sub.operator_mode;
  const modeName = $derived.by(() => {
    const known = MODES.find((m) => m.mode === opMode);
    return known ? t(known.label) : (value(opMode?.replaceAll('_', ' ')) ?? '—');
  });
  const scm = $derived(master() === 'SCM' && !snap?.sub.quantum);
  const cycles = $derived<Control[]>([
    { cycle: 'v_master_mode_cycle', label: fieldLabel(telemetry.def('master_mode'), 'master_mode'), text: value(master()) ?? '—', watch: master },
    { cycle: 'v_operator_mode_cycle_forward', label: t('panel.seat'), text: modeName, watch: seat },
  ]);
  const SWITCHED = ['gear', 'lights', 'doors_lock', 'pwr_engines', 'pwr_shields', 'pwr_weapons', 'ifcs_coupled', 'ifcs_speed_limiter', 'ifcs_g_safe', 'ifcs_esp', 'ifcs_gravity_comp', 'ifcs_cruise'];
  const LAMPS = ['pwr_plants', 'pwr_coolers', 'pwr_life_support', 'pwr_sensors', 'pwr_shield_emitters', 'pwr_gravity_gen', 'ifcs_prox_assist', 'boost_engaged', 'is_landed'];
  const ACTIONS = ['v_atc_request', 'v_flightready', 'v_invoke_ping', 'v_scanning_trigger_scan', 'v_target_hail', 'v_toggle_docking_request', 'v_ifcs_reset_gmeter_max']
    .map((name) => SHIP.find((a) => a.name === name)!);
  const settings = Object.keys(WEAPON_SWITCHES);
  const settingsKnown = $derived(settings.some((id) => telemetry.field(id) !== undefined));

  // Vehicles
  const DRIVE = ['pwr_engines', 'pwr_shields', 'pwr_weapons', 'lights', 'doors_lock', 'ifcs_speed_limiter'];
  const FIRE = ['turret_light_amp', 'wpn_gimbal', 'wpn_stagger', 'wpn_prec_lines', 'wpn_lag_pip', 'wpn_single_pip'];

  // Crew: the buttons of the mode under their headings.
  const modeGroups = $derived.by(() => {
    const out: { title?: MessageKey; items: ActionDef[] }[] = [];
    for (const a of actions.on ? (MODE_ACTIONS[opMode ?? ''] ?? []) : []) {
      const last = out[out.length - 1];
      if (last && last.title === a.group) last.items.push(a);
      else out.push({ title: a.group, items: [a] });
    }
    return out;
  });
  const modes = $derived(tr(MODES).map((m) => ({ ...m, active: m.mode === opMode, toggle: true })));
  // Without buttons the ship has the large place.
  const shipInSeat = $derived(!modeGroups.length && !!vehicle);

  const pressure = $derived(telemetry.field('pressure'));
  const vacuum = $derived(pressure?.value !== undefined && pressure.value < 1);
  const locked = $derived(telemetry.link === 'unauthorized');

  interface Plan {
    /** All panels of the screen; `false` leaves one out. */
    panels: Record<string, boolean | undefined>;
    side: Node;
    upright: Node;
    sizes: Record<string, Size | undefined>;
  }
  const VITALS: Size = [1, 116];
  const PLACE: Size = [0.6, 118];
  const CONTRACT: Size = [0.6, 118];
  const SEATED_ROW: Size = [0, 104];
  // On its side with the bars of the browser: one weapon group less.
  const low = $derived(!display.upright && display.height < 720);
  const boxes = $derived(Math.min(groups, low ? 2 : 3));

  const plan = $derived.by((): Plan => {
    const up = display.upright;
    switch (screen) {
      case 'pilot':
        return {
          panels: { nav: true, ship: true, controls: true, lamps: true, weapons: armed, actions: actions.on, contract },
          side: row(alertCol(36, 'nav', 'ship'), col(34, 'controls', 'lamps'), col(34, 'weapons', 'actions', 'contract')),
          upright: row(alertCol(1, 'nav', 'ship', 'weapons'), col(1, 'controls', 'lamps', 'actions', 'contract')),
          sizes: { nav: [0.5, 342], ship: [1, up ? 270 : 206], controls: [2, 330], lamps: [0, 166], weapons: [1, (low ? 184 : 215) + 47 * boxes], actions: [1.2, 219], contract: [actions.on ? 0 : 1, 118] },
        };
      case 'ground':
        return {
          panels: { driving: true, warnings: true, switches: true, weapons: armed, vitals: true, location: up, contract },
          side: row(alertCol(36, 'driving', 'warnings'), col(34, 'switches'), col(32, 'weapons', 'vitals', 'contract')),
          upright: col(1, row(alertCol(1, 'driving', 'warnings'), 'switches'), row('weapons', 'vitals'), row('location', 'contract')),
          sizes: { driving: [3, 330], warnings: [0, 108], switches: [3, 380], weapons: [0.2, 92 + 47 * boxes], vitals: VITALS, location: [0, 118], contract: [0, 118] },
        };
      case 'seat':
        return {
          panels: { seat: true, weapons: armed, vitals: true, location: true, contract },
          side: row(col(66, alertCol(1, 'seat'), 'weapons'), col(36, 'vitals', 'location', 'contract')),
          upright: col(1, alertCol(1, 'seat'), 'weapons', row('vitals', col(1, 'location', 'contract'))),
          sizes: { seat: [1.2, 220], weapons: [1, (low ? 184 : 215) + 47 * boxes], vitals: VITALS, location: PLACE, contract: CONTRACT },
        };
      case 'on_foot': {
        const touch = actions.on && !eva;
        return {
          panels: { vitals: true, environment: true, character: touch, emotes: touch, location: true, contract },
          side: touch
            ? row(alertCol(36, 'vitals', 'environment'), col(68, 'character', 'emotes', row('location', 'contract')))
            : col(1, row(alertCol(1, 'vitals'), 'environment'), row('location', 'contract')),
          upright: touch
            ? col(1, row(alertCol(1, 'vitals'), 'environment'), 'character', 'emotes', row('location', 'contract'))
            : col(1, alertCol(1, 'vitals'), 'environment', 'location', 'contract'),
          sizes: { vitals: [1.2, up && touch ? 250 : 240], environment: [1, up && touch ? 250 : 220], character: [0, 106], emotes: [3.4, 340], location: [touch ? 0 : 0.3, 118], contract: [touch ? 0 : 0.3, 118] },
        };
      }
      case 'crew':
        return {
          panels: { seat: true, ship: !shipInSeat, vitals: true, location: true, contract, character: actions.on },
          side: shipInSeat
            ? row(col(66, 'seat'), alertCol(36, 'vitals', 'location', 'contract', 'character'))
            : row(col(66, 'seat', row('location', 'contract')), alertCol(36, 'ship', 'vitals', 'character')),
          upright: shipInSeat
            ? col(1, 'seat', row(alertCol(1, 'vitals', 'character'), col(1, 'location', 'contract')))
            : col(1, 'seat', row('ship', alertCol(1, 'vitals', 'location', 'contract', 'character'))),
          sizes: { seat: [up ? (shipInSeat ? 4 : 3) : 6, shipInSeat || modeGroups.length < 2 ? 330 : 440], ship: [2, 250], vitals: VITALS, location: up || shipInSeat ? PLACE : [0, 118], contract: up || shipInSeat ? CONTRACT : [0, 118], character: SEATED_ROW },
        };
      case 'turret':
        return {
          panels: { gunner: true, ship: true, fire: true, vitals: true, location: true, contract },
          side: row(alertCol(33, 'gunner', 'fire'), col(42, 'ship'), col(30, 'vitals', 'location', 'contract')),
          upright: col(1, alertCol(1, 'ship'), row('gunner', col(1, 'fire', 'vitals')), row('location', 'contract')),
          sizes: { gunner: [2, 60 + 47 * boxes], ship: [4, 300], fire: [0, up ? 134 : 176], vitals: VITALS, location: up ? [0, 118] : PLACE, contract: up ? [0, 118] : CONTRACT },
        };
      case 'offline':
        return {
          panels: { clock: !locked, services: !locked && !!standby.rsi?.show && !!(standby.rsi.report || standby.rsi.failed), link: true, weather: !locked },
          side: row(col(54, 'clock', 'services', 'link'), col(46, 'weather')),
          upright: col(1, 'clock', 'link', 'weather', 'services'),
          sizes: { clock: [0.2, 130], services: [0, up ? 100 : 190], link: [1, 260], weather: [2, 380] },
        };
    }
  });
  const designed = $derived(Object.keys(plan.panels).filter((id) => plan.panels[id]));
</script>

<TabletGrid {screen} {designed} tree={display.upright ? plan.upright : plan.side} sizes={plan.sizes} {panel} />

{#snippet ring()}<div class="t-ring"><ShieldFaces labels /></div>{/snippet}

{#snippet shipValues()}
  {#if ship || !snap?.data.present.vehicle || snap?.context.kind !== 'pilot'}{@render ring()}{/if}
  <div class="cols"><Meter id="shields" tone="info" /><Meter id="hull" /></div>
  <Annunciators columns={5} />
{/snippet}

{#snippet weaponSettings()}
  {#if settingsKnown}<div class="t-keys"><Controls items={settings.map((lamp) => ({ lamp }))} /></div>{/if}
{/snippet}

{#snippet panel(id: string)}
  {#if id === 'nav'}
    <Panel title={t('panel.navigation')} stretch>
      <div class="t-spread">
        <Readout id="speed" size="xl" />
        <div class="t-three">
          <Readout id="radar_alt" size="l" />
          <VerticalSpeed />
          <Readout id="g_current" size="l" />
        </div>
        <Compass />
        {#if ship && !scm}<Tap name="v_toggle_qdrive_engagement" block watch={() => telemetry.snap?.sub.quantum}><QuantumBar compact /></Tap>{/if}
        <div class={['cols', { three: ship && scm }]} style:--n={ship && scm ? 3 : 2}>
          <Meter id="h2_fuel" />
          {#if ship && scm}<Meter id="qt_fuel" tone="info" />{/if}
          <Meter id="boost_reserves" />
        </div>
        <Location inline />
      </div>
    </Panel>
  {:else if id === 'ship'}
    <Panel title={vehicle?.name || actor?.seat?.vehicle || t('panel.vehicle')} stretch center={!vehicle}>
      {#if vehicle}{@render shipValues()}{:else}<p class="t-note">{t('ship.no_data')}</p>{/if}
    </Panel>
  {:else if id === 'controls'}
    <Panel title={t('panel.controls')} stretch>
      <Controls columns={2} items={cycles} />
      <div class="t-keys t-fill"><Controls items={SWITCHED.map((lamp) => ({ lamp }))} /></div>
    </Panel>
  {:else if id === 'lamps'}
    <Panel title={t('panel.systems')} stretch><div class="t-lamps"><Flags ids={LAMPS} columns={3} stretch /></div></Panel>
  {:else if id === 'weapons'}
    <Panel title={t('panel.weapons')} stretch>
      {#snippet aside()}<WeaponsHead />{/snippet}
      <Weapons max={low ? 2 : 3} head={false} boxed />
      {#if screen !== 'ground'}{@render weaponSettings()}{/if}
    </Panel>
  {:else if id === 'actions'}
    <Panel title={t('panel.actions')} stretch>
      <div class="t-keys t-fill"><Controls items={[...(ship ? ACTIONS : []), ...SEATED].map((action) => ({ action }))} /></div>
    </Panel>
  {:else if id === 'contract'}
    <ContractPanel />
  {:else if id === 'location'}
    <Panel title={t('panel.location')} stretch center><Location /></Panel>
  {:else if id === 'vitals'}
    <VitalsPanel title={t(eva ? 'panel.eva_vitals' : 'panel.vitals')} full={screen === 'on_foot'} />
  {:else if id === 'environment'}
    <Panel title={t('panel.environment')} stretch>
      {#snippet aside()}{#if vacuum}<span class="tag info">{t('head.vacuum')}</span>{/if}{/snippet}
      <div class="t-pairs">
        <Readout id="ext_temp" size="l" />
        <Readout id="gravity" size="l" />
        <Readout id="pressure" size="l" />
        <Readout id="ambient_radiation" size="l" />
      </div>
      <div class="t-lamps t-low"><Flags ids={['breathable', 'armistice_zone']} columns={2} /></div>
      <div class="t-line"><Readout id="uec" label={t('location.balance')} size="l" short /></div>
    </Panel>
  {:else if id === 'character'}
    <Panel title={t('panel.character_actions')} stretch>
      <div class="t-actions"><ActionGrid items={tr(screen === 'crew' ? SEATED : CHARACTER)} columns={screen === 'crew' ? 2 : 5} /></div>
    </Panel>
  {:else if id === 'emotes'}
    <EmotesPanel columns={7} />
  {:else if id === 'seat' && screen === 'crew'}
    <Panel title={seatTitle(actor, t('panel.seat'))} stretch>
      <div class="t-mode">{value(opMode?.replaceAll('_', ' ')) ?? t('crew.station')}</div>
      {#if actions.on}
        <div class="t-label">{t('crew.station_mode')}</div>
        <div class="t-actions t-modes"><ActionGrid items={modes} columns={7} /></div>
      {/if}
      {#if modeGroups.length}
        <div class="t-groups">
          {#each modeGroups as g, i (i)}
            <div class={['t-group', { half: g.items.length < 3 }]}>
              {#if g.title}<div class="t-label">{t(g.title)}</div>{/if}
              <div class="t-keys t-fill">
                <ActionGrid items={tr(g.items)} columns={g.title ? g.items.length : g.items.length === 4 ? 2 : g.items.length} />
              </div>
            </div>
          {/each}
        </div>
      {:else if shipInSeat}
        <div class="t-label t-name">{vehicle?.name || actor?.seat?.vehicle || t('panel.vehicle')}</div>
        <div class="t-large">{@render shipValues()}</div>
      {/if}
    </Panel>
  {:else if id === 'gunner'}
    <Panel title={seatTitle(actor, t('panel.turret'))} stretch center={!armed}>
      {#snippet aside()}{#if armed}<WeaponsHead />{/if}{/snippet}
      {#if armed}<Weapons max={display.upright ? 5 : 7} head={false} boxed countermeasures={false} />
      {:else}<div class="t-mode">{value(opMode?.replaceAll('_', ' ')) ?? t('panel.turret')}</div>{/if}
    </Panel>
  {:else if id === 'fire'}
    <Panel title={t('panel.fire_control')} stretch><div class="t-lamps"><Flags ids={FIRE} columns={display.upright ? 3 : 2} stretch /></div></Panel>
  {:else if id === 'driving'}
    <Panel title={t('panel.driving')} stretch>
      <div class="t-spread">
        <Readout id="speed" size="xl" />
        <div class="cols"><VerticalSpeed /><Readout id="g_current" size="l" /></div>
        <Compass />
        <Meter id="hull" size="xl" />
        <Meter id="boost_reserves" size="xl" />
        <Meter id="h2_fuel" size="xl" />
        {#if !display.upright}<Location inline />{/if}
      </div>
    </Panel>
  {:else if id === 'warnings'}
    <Panel title={t('annunciator.title')} stretch><Annunciators columns={5} title={false} /></Panel>
  {:else if id === 'switches'}
    <Panel title={t('panel.systems')} stretch>
      <div class="t-keys t-fill"><Controls columns={2} items={DRIVE.map((lamp) => ({ lamp }))} /></div>
      <div class="t-lamps t-low"><Flags ids={LAMPS.slice(0, 6)} columns={3} /></div>
    </Panel>
  {:else if id === 'seat'}
    <Panel title={actor?.seat?.vehicle || t('panel.vehicle')} stretch>
      <div class="t-who">
        <div class="t-mode">{value(actor?.seat?.position) || t('context.pilot')}</div>
        <p class="t-note">{t('pilot.no_vehicle_data')}</p>
      </div>
      <div class="t-actions"><ActionGrid items={tr(VEHICLE)} columns={5} /></div>
    </Panel>
  {:else if id === 'link'}
    <StandbyLink />
  {:else if id === 'services'}
    <Panel stretch center><RsiServices /></Panel>
  {:else if id === 'clock'}
    <ClockPanel />
  {:else if id === 'weather'}
    <WeatherPanel />
  {/if}
{/snippet}
