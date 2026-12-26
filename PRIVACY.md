# Data & privacy

What RustyMFD does with your data, so you know before you install it:

- **What it reads**: the telemetry stream of your own game session through the official
  telemetry service (vitals, location, vehicle state, contract, and so on; the
  data explorer shows every field). It reads nothing else from the game or your PC; it
  only checks whether the RSI Launcher's file exists, for the button that starts it.
- **Where it goes**: only to the screens you open. The integrated web server listens on this
  computer only (`127.0.0.1`) unless you allow other devices in Setup (or with `--bind`), and
  those then need the access token. There is no cloud service, no account, no analytics and no
  telemetry of our own.
- **Update check**: at start and every six hours (sooner after a failed check: after 5 minutes,
  then at growing intervals), RustyMFD downloads one small file
  (`latest.json`) from this project's GitHub releases to see whether a newer version exists.
  GitHub sees your IP address, as with any download; nothing else is sent. Switch it off in
  *Setup › Updates* or with `[updates] check = false` in `config.toml`. Updates are downloaded
  and installed only when you press *Update now*, and only if their signature matches this
  project's key.
  Like the game's own service, the local network connection is not encrypted: allow other
  devices only on a network you trust.
- **Weather**: off until you enter a place. Then RustyMFD asks [wttr.in](https://wttr.in) for the
  weather there, at most every 30 minutes, and only while a standby
  screen or the settings are open. wttr.in sees the place and your IP address; no telemetry is sent.
  To stop it, press *Switch weather off* in *Setup › Standby screen*.
- **Status of the RSI services**: while a standby screen or the settings are open, RustyMFD asks
  `status.robertsspaceindustries.com` every 5 minutes. RSI sees your IP address; no telemetry is
  sent. To stop it, untick *Show the status of the RSI services* in *Setup › Standby screen*.
- **What it stores**: settings in `config.toml` (game address, profile, web server token, the place
  for the weather, the launcher's path if you set one), your
  own display profiles, and the passphrase in the OS keyring if you tick *Remember*. The
  passphrase is never written to a file or a log. `--record` writes a capture file only when
  you ask for it; captures contain your telemetry, so share them with care.
- **Deleting**: switch *Start with the computer* off if you use the portable version or Linux,
  remove the `rusty-mfd` folder in your config directory (`%APPDATA%` on Windows,
  `~/.config` on Linux), and *Forget* the passphrase in Setup (or delete the
  `rusty-mfd` entry in your keyring).
- **Game actions**: off unless you switch them on, and only on this computer. Then only a
  control you press triggers one; telemetry never does. Each triggered action is logged with the
  address of the device that sent it.
- **Limitations**: the game reports neither the helmet nor a cooldown timer; the breathing alerts
  and the cooldown display are derived from other values. They are an aid, not a
  guarantee.

**Support and privacy contact**: please open an issue at
<https://github.com/Miwshera/rusty-mfd/issues>.
