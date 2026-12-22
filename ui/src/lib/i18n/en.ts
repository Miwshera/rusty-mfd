// English: the source language. Every key used in the UI is defined here; other languages
// translate what they can and fall back to these texts for the rest.
//
// `{name}` in a text is replaced by the parameter of that name, see `t()` in index.svelte.ts.

export const en = {
  // Contexts, as the rail and the data explorer name them.
  'context.offline': 'Offline',
  'context.connecting': 'Connecting',
  'context.auth_failed': 'Passphrase',
  'context.menu': 'Menu',
  'context.loading': 'Loading',
  'context.no_character': 'In game',
  'context.on_foot': 'On foot',
  'context.eva': 'EVA',
  'context.pilot': 'Pilot',
  'context.turret': 'Turret',
  'context.crew': 'Crew',
  'context.seated': 'Seated',

  'rail.auto': 'AUTO',
  'rail.auto.hint': 'Follow the game',
  'rail.data': 'Data',
  'rail.setup': 'Setup',

  // Panel titles shared by several screens.
  'panel.vitals': 'Vitals',
  'panel.eva_vitals': 'EVA · Vitals',
  'panel.environment': 'Environment',
  'panel.location': 'Location',
  'panel.contract': 'Contract',
  'panel.weapons': 'Weapons',
  'panel.quantum': 'Quantum',
  'panel.navigation': 'Navigation',
  'panel.vehicle': 'Vehicle',
  'panel.fuel': 'Fuel & boost',
  'panel.systems': 'Systems',
  'panel.power': 'Power',
  'panel.flight_control': 'Flight control',
  'panel.fire_control': 'Fire control',
  'panel.turret': 'Turret',
  'panel.seat': 'Seat',

  'offline.token.title': 'Token required',
  'offline.token.text':
    'This device is not on the computer that runs RustyMFD. Open the link with ?token=… from the settings on that computer.',
  'offline.link': 'Connecting to RustyMFD…',
  'offline.auth_failed': 'Passphrase rejected',
  'offline.connecting.title': 'Connecting to the game…',
  'offline.connecting.text': 'Start Star Citizen and turn on Game Telemetry.',
  'offline.connected.title': 'Connected',
  'offline.connected.text': 'Waiting for telemetry…',
  'offline.unreachable.title': 'Game not reachable',
  'offline.unreachable.text':
    'Start Star Citizen and turn on Game Telemetry in Options › Comms, FOIP, VR & Head Tracking.',
  'offline.open_settings': 'Open settings',

  'menu.loading': 'Loading…',
  'menu.loading.menu': 'Loading the main menu…',
  'menu.loading.universe': 'Loading the universe…',
  'menu.loading.game': 'Loading the game…',
  'menu.main': 'Main menu',
  'menu.in_game': 'In game',
  'layout.edit': 'Arrange',
  'layout.edit.hint': 'Swap the panels of this screen',
  'layout.hint': 'Drag a panel onto another to swap them, or tap one and then the other.',
  'layout.reset': 'Reset',
  'layout.done': 'Done',

  'pilot.seat_mode': 'Seat mode',
  'pilot.no_vehicle_data': 'The game sends no vehicle data for this seat.',

  'crew.station': 'Crew station',

  'quantum.travel': 'Quantum travel',
  'quantum.navigation': 'Quantum navigation',
  'quantum.no_drive': 'No quantum drive',
  'quantum.off': 'Quantum drive off',
  'quantum.ready': 'Quantum drive ready',
  'quantum.fuel': '{fuel} fuel',
  'quantum.left': '{distance} left',
  'quantum.cooldown': 'Cooldown',
  'quantum.spool': 'SPOOL {pct}',
  'quantum.drive_spool': 'DRIVE SPOOL {pct}',
  'quantum.calibration': 'CALIBRATION {pct}',
  'quantum.step.spooling': 'SPOOLING',
  'quantum.step.spooled': 'SPOOLED',
  'quantum.step.calibrating': 'CALIBRATING',
  'quantum.step.ready': 'READY',

  'contract.objectives': '{done}/{total} objectives',
  'contract.left': '{time} left',
  'contract.none': 'No tracked contract',

  'location.unknown': 'Location unknown',
  'location.armistice': 'ARMISTICE',
  'location.no_armistice': 'NO ARMISTICE',
  'compass.n': 'N',
  'compass.e': 'E',
  'compass.s': 'S',
  'compass.w': 'W',

  'weapons.preset': 'Preset {n}',
  'weapons.ready': '{ready}/{total} ready',
  'weapons.none': 'No weapon controls',

  'annunciator.no_data': 'no data',
  'annunciator.title': 'WARNINGS',

  'alert.mute': 'MUTE',
  'alert.mute.hint': 'Silence until it clears',
  'alert.unbreathable.title': 'Air not breathable',
  'alert.unbreathable.detail': 'Is your helmet on?',
  'alert.oxygen_low.title': 'Oxygen {pct}%',
  'alert.oxygen_low.detail': 'Air not breathable. Check helmet and suit supply!',

  'explorer.context': 'Context',
  'explorer.menu_open': 'MENU OPEN',
  'explorer.with_data': 'with data only',
  'explorer.tab.vehicle': 'Vehicle',
  'explorer.tab.actor': 'Actor',
  'explorer.tab.weapons': 'Weapons',
  'explorer.tab.turret': 'Turret',
  'explorer.tab.game': 'Game',
  'explorer.tab.force_feedback': 'Force FB',
  'explorer.tab.data': 'Data',
  'explorer.tab.other': 'Other',

  'settings.connection': 'Game connection',
  'settings.source': 'Data source: {kind} {name}. No game connection needed.',
  'settings.game': 'Game:',
  'settings.address': 'Address',
  'settings.passphrase': 'Passphrase',
  'settings.passphrase.stored': 'stored in the OS keyring',
  'settings.passphrase.where': 'Options › Comms, FOIP, VR & Head Tracking',
  'settings.remember': 'Remember in the OS keyring',
  'settings.connect': 'Connect',
  'settings.forget': 'Forget passphrase',
  'settings.msg.connecting': 'Connecting…',
  'settings.msg.forgotten': 'Passphrase removed',
  'settings.msg.saved': 'Saved',
  'settings.msg.units': 'Units saved',
  'settings.msg.default_profile': 'Default profile saved',

  'settings.profile.title': 'Display profile',
  'settings.profile.device': 'This device:',
  'settings.profile.touch': 'touch',
  'settings.profile.label': 'Profile',
  'settings.profile.use': 'Use here',
  'settings.profile.default': 'Set as default',
  'settings.profile.hint_app': 'The window takes the size of the profile and keeps it for the next start.',
  'settings.profile.hint':
    'The default applies to the app window and to devices that open the page without ?profile=.',

  'settings.device.title': 'This device',
  'settings.language': 'Language',
  'settings.language.hint':
    'Field names and values the game sends stay in English where no translation exists yet.',
  'settings.rail': 'Navigation bar',
  'settings.rail.auto': 'Automatic',
  'settings.rail.top': 'Top',
  'settings.rail.bottom': 'Bottom',
  'settings.rail.left': 'Left',
  'settings.rail.right': 'Right',
  'settings.rail.hint': 'Automatic: at the side on bar displays, at the bottom in portrait, else on top.',
  'settings.debug': 'Debug strip',
  'settings.debug.off': 'Off',
  'settings.debug.top': 'Top',
  'settings.debug.bottom': 'Bottom',
  'settings.debug.hint': 'Frame rates, ping, server and shard in one line across the screen, while the game sends its debug statistics.',
  'debug.net': 'NET',
  'debug.server_frame': 'SRV FRAME',
  'debug.hitches': 'HITCHES',
  'debug.shard': 'SHARD',
  'debug.none': 'No debug statistics from the game',

  'settings.units.title': 'Units',
  'settings.units.speed': 'Speed',
  'settings.units.ms': 'm/s (as the game sends it)',
  'settings.units.temperature': 'Temperature',
  'settings.units.hint': 'For every screen and device. Other tools can ask for their own:',

  'settings.alerts.title': 'Alerts',
  'settings.alerts.sound': 'Alarm sound on this device',
  'settings.alerts.test_warning': 'Test warning',
  'settings.alerts.test_alarm': 'Test alarm',
  'settings.alerts.hint':
    'The game does not report the helmet. RustyMFD warns when the air is not breathable and sounds the alarm when the oxygen gauge drops there.',

  'settings.custom.title': 'Custom display',
  'settings.custom.width': 'Width',
  'settings.custom.height': 'Height',
  'settings.custom.layout': 'Layout',
  'settings.custom.density': 'Density',
  'settings.custom.touch': 'Touch screen',
  'settings.custom.from_size': 'Layout from size',
  'settings.custom.save': 'Save & use',
  'settings.layout.bar': 'bar',
  'settings.layout.wide': 'wide',
  'settings.layout.standard': 'standard',
  'settings.layout.portrait': 'portrait',
  'settings.density.compact': 'compact',
  'settings.density.normal': 'normal',
  'settings.density.comfortable': 'comfortable',

  'settings.devices.title': 'Other devices',
  'settings.devices.open': 'Open one of these on a tablet, phone or second PC:',
  'settings.devices.local':
    'The web server only accepts this computer ({addr}). Start with --bind 0.0.0.0 to use the display from other devices.',
  'settings.devices.token': 'Token:',

  'update.available': 'RustyMFD {version} is available',
  'update.current': 'You have {version}.',
  'update.install': 'Update now',
  'update.download': 'Download',
  'update.later': 'Later',
  'update.notes': "What's new",
  'update.downloading': 'Downloading {version}…',
  'update.downloading.pct': 'Downloading {version}… {pct}%',
  'update.installing': 'Installing {version}. RustyMFD restarts in a moment.',
  'update.failed': 'The update failed: {message}',
  'update.manual': 'This copy cannot update itself. Download the new version and replace it.',
  'update.remote': 'Install it on the computer that runs RustyMFD.',

  'settings.updates.title': 'Updates',
  'settings.updates.version': 'Version',
  'settings.updates.auto': 'Check for new versions',
  'settings.updates.check': 'Check now',
  'settings.updates.checking': 'Checking…',
  'settings.updates.up_to_date': 'You have the newest version.',
  'settings.updates.available': 'Version {version} is available.',
  'settings.updates.error': 'The check failed: {message}',
  'settings.updates.off': 'Checks are off.',
  'settings.updates.privacy':
    'A check downloads one small file from GitHub, which sees your IP address. Nothing else is sent. Updates install only when you press the button.',

  'settings.game.connected': 'Connected',

  'settings.group.display': 'Display & custom',

  'settings.group.device': 'This device & units',

  'settings.group.alerts': 'Alerts & other devices',

  'settings.alerts.on': 'Sound on',

  'settings.alerts.off': 'Sound off',

  'settings.devices.local_only': 'This computer only',

  'settings.devices.shared': 'Open to other devices',

  'settings.copy': 'Copy',

  'settings.copied': 'Copied',

  'about.open': 'About RustyMFD',

  'about.close': 'Close',
  'settings.about.license': 'free and open source (Apache 2.0)',
  'settings.about.independent':
    'This project is unofficial and independent. It is neither endorsed nor supported by Roberts Space Industries or Cloud Imperium Games.',
  'settings.about.privacy':
    'Your telemetry stays on this computer and the devices you connect. No cloud, no analytics; the only connection to the internet is the optional update check. The Star Citizen SDK parts are licensed for free, non-commercial use only.',
  'settings.about.trademarks':
    'Star Citizen®, Squadron 42®, Roberts Space Industries® and Cloud Imperium® are registered trademarks of Cloud Imperium Rights LLC.',
} as const;

export type MessageKey = keyof typeof en;
export type Messages = Record<MessageKey, string>;
