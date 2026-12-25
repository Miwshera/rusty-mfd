# RustyMFD

Star Citizen telemetry on external displays: a Lian Li 8.8" strip, a Corsair Xeneon Edge, a
tablet, a Raspberry Pi screen or any browser. The screens follow what you do in game: on foot,
EVA, flying, driving, in a turret or at a crew station.

> **This project is unofficial and independent. It is neither endorsed nor supported by Roberts
> Space Industries or Cloud Imperium Games.** It is compatible with the
> [Star Citizen SDK](https://github.com/cig-oss/starcitizen-sdk), whose licence allows free,
> **non-commercial** use only. RustyMFD is and stays free: no fees, ads or paid features.
> See [Licences](#licences).

## Features

- **Context screens** that switch automatically (on foot, EVA, pilot, turret, crew, menu), with a
  short debounce so that they do not flicker. Pin any screen by tapping it in the navigation
  bar. The bar sits on top, at the bottom or at a side (per device, `?rail=top`) and shows health,
  money, frame rates and ping.
- **Standby screen** while the game is closed: the time, the weather at a place you choose, the
  status of the RSI services, and a button that starts the RSI Launcher. See [Standby screen](#standby-screen).
- **Quantum travel**: spool and calibration, then destination, progress, ETA and distance left,
  then the cooldown.
- **Breathing alerts**: a warning when the air around you is not breathable, and an alarm (with
  sound) when the oxygen gauge drops in such air. The game does not report the helmet, so this is the next best
  thing for people who forget theirs.
- **Any monitor or dedicated display**: the default profile *Auto adjust* fills the window and
  arranges the panels for its shape. There are fixed profiles for dedicated displays, and you can
  define your own. See [Supported displays](#supported-displays).
- **Touch controls (game actions)**, off until you switch them on: lamps such as shields,
  decoupled or lights become switches, and buttons appear for radar ping, scan, landing request,
  helmet, flashlight, the station modes of crew seats (salvage, mining, scan), and 34 emotes.
  See [Game actions](#game-actions).
- **Data explorer**: every field the game sends, live, grouped by sub-frame. Use it to see what
  the API offers in each situation.
- **On other devices too**: switch on access for tablets, phones and other PCs in your network
  (token-protected) in the settings, next to the app window or while RustyMFD is hidden in the
  system tray.
- **Languages**: English (default), German, Spanish, French and Polish, chosen per device in the
  settings or with `?lang=de` (`es`, `fr`, `pl`). Adding a language is one file, see
  [Translations](#translations).
- **Record and replay** sessions, and generated **mock scenarios**, to work without the game.
- **Updates with one click**: the installed app tells you about a new version and installs it
  when you press the button (never on its own). The check can be switched off.

## Install

Download for your system (always the newest release). Install it, or use the portable version:
unpack it anywhere and start it, nothing is installed.

| System | Install | Portable |
|---|---|---|
| Windows 10/11 | [rusty-mfd-installer-windows.zip](https://github.com/Miwshera/rusty-mfd/releases/latest/download/rusty-mfd-installer-windows.zip): unpack, start the installer (no admin rights needed) | [rusty-mfd-portable-windows.zip](https://github.com/Miwshera/rusty-mfd/releases/latest/download/rusty-mfd-portable-windows.zip): unpack, start `rusty-mfd.exe` |
| Linux x86_64 | [rusty-mfd-installer-linux.AppImage](https://github.com/Miwshera/rusty-mfd/releases/latest/download/rusty-mfd-installer-linux.AppImage): `chmod +x`, then start | [rusty-mfd-portable-linux.tar.gz](https://github.com/Miwshera/rusty-mfd/releases/latest/download/rusty-mfd-portable-linux.tar.gz): unpack, start `rusty-mfd` |

**Updates**: RustyMFD tells you when a new version exists and updates itself when you press
*Update now*, installed and portable alike (a portable copy needs write access to its folder).

All versions and release notes: [Releases](https://github.com/Miwshera/rusty-mfd/releases).

**Linux**: take the AppImage if you are unsure, it brings WebKitGTK and the tray library along. The
portable version uses those of your system and does not start without WebKitGTK 4.1, not even with
`--headless`. Both need glibc 2.35 or newer (for example Ubuntu 22.04, Debian 12).

| For the portable version | Arch | Debian/Ubuntu | Fedora |
|---|---|---|---|
| WebKitGTK (required) | `webkit2gtk-4.1` | `libwebkit2gtk-4.1-0` | `webkit2gtk4.1` |
| Tray icon | `libayatana-appindicator` | `libayatana-appindicator3-1` | `libayatana-appindicator-gtk3` |
| Alarm sounds | `gst-plugins-good` | `gstreamer1.0-plugins-good` | `gstreamer1-plugins-good` |

**Windows SmartScreen**: the Windows builds are not code-signed (see
[CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md)), so Windows may warn *"Windows protected your
PC"* when you start a new download. Click **More info**, then **Run anyway**. To be sure that you
have the genuine file, compare its SHA-256 (`Get-FileHash rusty-mfd-installer-windows.zip` in
PowerShell) with `SHA256SUMS.txt` of the same release.

## Set up the game

1. In Star Citizen, open **Options › Comms, FOIP, VR & Head Tracking** and set
   **Game Telemetry** to **Yes**.
2. Click **Game Telemetry Passphrase** to copy the passphrase.
3. Start RustyMFD, open **Setup** and paste the passphrase. Tick *Remember* to keep it in the
   OS keyring (Windows Credential Manager, Secret Service on Linux). It is never written to the
   config file.

To run RustyMFD on another computer than the game (for example a laptop with a touch screen),
set **Local Services Access** to **External** in the game and start RustyMFD with
`--game <gaming-pc-ip>:2942`. The game's connection is not encrypted: use this only on a network
you trust.

## Usage

```sh
rusty-mfd                                   # window with the default profile
rusty-mfd --profile lian-li-us88v1 --fullscreen
rusty-mfd --list-profiles                   # profiles and their ids
rusty-mfd --list-monitors                   # monitors for --monitor
rusty-mfd --minimized                       # start in the system tray
rusty-mfd --headless                        # advanced, no window: http://127.0.0.1:2943/
rusty-mfd --headless --bind 0.0.0.0         # open to other devices for this run (token required)
rusty-mfd --http-port 8080                  # another port for this run
rusty-mfd --headless --profile fit-window   # browsers' default profile for this run
```

The window opens on the monitor given with `--monitor <index|name>`, else on one whose resolution
matches the profile, else where it was last closed, else on the primary monitor.
For a dedicated display, tick **Setup › Display profile › Fullscreen without frame** (or press
F11 in the window, or start with `--fullscreen`): the window fills its monitor, also at the next start.
If the taskbar covers it, also tick **Always in front**. Other windows on that monitor then stay
behind RustyMFD, so do not use it on the monitor you play on. On Linux it depends on the desktop:
Wayland desktops often ignore it.

In fullscreen, **The game stays active when you tap** is on: tapping a control leaves mouse and
keyboard with the game. Only Setup and the filter on the Data screen take them, because you can type there.

**Start with the computer**: tick **Setup › Display profile › Start with the computer** in the app
window. RustyMFD then starts when you log in and opens on the same monitor as before; if that display
turns up a little later, the window moves there. On Windows this is an entry for your user, also
listed in the Task Manager under startup apps, which the uninstaller removes; on Linux it is
`~/.config/autostart/rusty-mfd.desktop`. If you use the portable version, switch this off before
you delete the folder. After moving the folder, start RustyMFD once by hand to correct the entry.

### Other devices

Tick **Setup › Other devices › Allow access from other devices** and press *Apply*. The same place
sets the port of the web server (default 2943). Both apply at once, without a restart, and stay for
the next start; open pages follow to a new port by themselves. The app window keeps working next to
the other devices. Only the computer that runs RustyMFD can change this. The system's firewall may
ask whether to allow RustyMFD: allow it in private networks.

`--bind <ip>` and `--http-port <port>` do the same from the command line, for that run only.
If the port is taken when the app window starts, RustyMFD uses a free one for this computer only,
and Setup asks you to choose another.

The log and **Setup › Other devices** show the URLs, for example
`http://192.168.1.20:2943/?token=…`. Setup also shows the address as a QR code for the camera of
your phone or tablet. The code contains the token, so do not show it in a stream. The browser
stores the token after the first visit. Requests to `127.0.0.1`/`localhost` from the computer that
runs RustyMFD need no token.

Phones and tablets fit the screens to themselves. Phones and 7" touch displays have screens of their
own: a few large values and the buttons, everything else under **More**. Turn the phone as you like:
upright the buttons stand below the values, on its side beside them. Tablets show all of
a situation on one page, in columns, on their side and upright; their panels can be arranged. Other browsers without `profile=` use the default
profile chosen in **Setup**. A profile given with `--headless --profile` applies to all of them (not
saved; choosing a default in Setup replaces it).

**Keeping the screen on**: while the game sends data, RustyMFD keeps the screen of Android phones
and tablets on (Chrome and browsers based on it; switch in **Setup › This device**). On iPhone and
iPad this is not possible over HTTP: set *Auto-Lock* to *Never* while you play.
RustyMFD's own window has the same switch, off by default: it keeps the computer's display on, and
the computer from locking itself, while the game is connected and the window is visible.

**Without the browser's bars**: on Android phones and tablets, press the fullscreen button in the
navigation bar. The browser ends fullscreen on every reload; the next tap brings it back. "Add to
Home screen" gives you an icon, but Android opens it in the browser, because the page comes over
HTTP. On iPhone and iPad, *Share › Add to Home Screen* opens RustyMFD without the bars.

URL parameters: `profile=<id>`, `screen=explorer|settings|pilot|…` (pin a screen), `rate=<hz>`.

### In the system tray

RustyMFD can keep running without its window, for example when you only use a tablet or phone. The
first time you close the window it asks whether to keep running in the system tray or to quit, and
remembers the answer. **Setup › Display profile** changes it, and can start RustyMFD minimized in
the tray (or start it with `--minimized`). Click the tray icon, or start RustyMFD again, to get
the window back; to quit, right-click the icon.

On Linux this needs a desktop with a system tray (GNOME: the AppIndicator extension) and
`libayatana-appindicator`. Without them, closing the window quits RustyMFD.

### Headless (advanced)

For computers without a graphical desktop, and for development: `--headless` runs only the web
server, with the access and port chosen in Setup. On Windows it opens a console window with the
log. On Linux the portable version needs WebKitGTK for this as well (see [Install](#install)).
Ctrl+C stops it. All settings can be changed while it runs: open `http://127.0.0.1:2943/` in a
browser on the same computer.

### Standby screen

While the game sends no telemetry, RustyMFD shows the state of the connection, the local time and,
if you want it, the weather. Set it up in **Setup › Standby screen**:

- **Place for the weather**: a city, a postcode or coordinates (`52.52,13.41`). Setup shows which
  place [wttr.in](https://wttr.in) found. Without a place the weather is off and nothing is sent.
- **Status of the RSI services**: a lamp for each service on
  [RSI's status page](https://status.robertsspaceindustries.com): green available, yellow degraded,
  orange partial outage, red outage, blue maintenance, gray if there is no answer. The names of open
  incidents appear below. You can switch it off.
- **Path of the RSI Launcher**: RustyMFD looks in the usual place, on Windows
  `C:\Program Files\Roberts Space Industries\RSI Launcher\RSI Launcher.exe`, on Linux the start
  script of the [LUG Helper](https://github.com/starcitizen-lug/lug-helper),
  `~/Games/star-citizen/sc-launch.sh`. If yours is elsewhere, enter the path of the program (on
  Linux: of an executable script). Only the computer that runs RustyMFD can change it.

The launcher starts only when you press the button, on that computer, also from a tablet or phone
with access. RustyMFD does nothing else with it: no arguments, no login, no automatic start.

### Game actions

RustyMFD can trigger game actions from touch controls: lamps with a matching toggle become
switches (a short bar on their bottom edge), other actions get buttons of their own, and the on-foot
screen gets character actions and emotes. Off by default.

Under **Setup › Favourite emotes** you pick the up to six emotes that stand first, for all devices.

1. In Star Citizen set **Game Telemetry Actions** to **Yes** (in the same options as *Game Telemetry*).
2. In RustyMFD open **Setup › Game actions** and tick *Allow game actions*. This works only on
   the computer that runs RustyMFD, not from another device.

`rusty-mfd --list-actions` prints what the game currently allows. RustyMFD offers only a fixed
selection of them, checked by its server: nothing that destroys, ejects or dumps cargo
(self-destruct, eject, emergency exit, jettison) and no device settings (VR, head tracking, FOIP).
A control acts when your finger comes up on it, however short the tap was. A slip of a few pixels
over the edge still counts, sliding further off does nothing; while panels are being arranged, nothing acts. While game actions are on,
every device with the access token can trigger them: share RustyMFD only on a network you trust.

### Supported displays

RustyMFD supports kinds of displays, not single models. It recognises the kind by itself; Setup
shows it. Sizes are in the browser's pixels, which are fewer than the ones in the data sheet.

| Kind | Recognised by | For | Tested with |
|---|---|---|---|
| Touch bar | 2.6:1 and wider, at least 600 high | reading and tapping | Corsair Xeneon Edge 2560×720 |
| Phone, 7" touch display | touch, shorter side below 600 | reading and tapping | 360×640 to 412×915, 800×480 |
| Tablet | touch, shorter side from 600 | reading and tapping | 744×1133 to 1024×1366 |
| Strip | 2.6:1 and wider, lower than 600 | reading | Lian Li 8.8" 1920×480 |
| Monitor | everything else | reading | 1920×1080, 2560×1440 |

Displays without touch show no buttons for game actions. **Setup › This device › Show buttons**
brings them back, for example for the mouse. Displays narrower than 360 pixels are not supported.

### Display profiles

Put JSON files into `<config dir>/rusty-mfd/profiles/` (`%APPDATA%\rusty-mfd\profiles` on
Windows, `~/.config/rusty-mfd/profiles` on Linux):

```json
{
  "id": "lian-li-us88v1",
  "name": "Lian Li 8.8\" Universal Screen",
  "width": 1920,
  "height": 480,
  "touch": false,
  "layout": "bar",
  "density": "compact"
}
```

`layout`: `bar` (3:1 and wider), `wide`, `standard`, `portrait`. `density`: `compact`, `normal`,
`comfortable`. `touch: true` enlarges every tap target. Optional `"fill": true` makes the UI fill
the window instead of drawing a `width`×`height` canvas; the layout then follows the window's
shape, and the app window opens maximized.

### For other devices and tools: the WebSocket

`ws://<host>:2943/ws?token=…&rate=5&fields=speed,qt_eta,health` sends JSON text messages:

- `{"type":"hello", "version", "mode", "profile", "catalog":[…]}` once: the field definitions.
- `{"type":"snapshot", "seq", "status", "context", "sub", "fields", "data", "alerts"}` up to
  `rate` times a second. `fields` maps field ids to `{text, value, max, on, level, state}`;
  `text` is formatted by the SDK's field catalog. `data` holds location, contract, weapons,
  quantum progress and recent events; `alerts` the breathing alerts.

Units follow **Setup › Units** (speed in km/h, mph or m/s; temperatures in °C or °F). A client can
ask for its own with `speed=kmh|mph|ms` and `temperature=celsius|fahrenheit`; `value` and `max`
are converted too.

`GET /api/snapshot` returns the newest snapshot once; `GET /api/health` needs no token.

## Build

Prerequisites:

- Rust 1.90 or later
- `protoc` (Protocol Buffers compiler), needed by the SDK
- Node.js 20 or later with npm: `cargo build` builds the UI in `ui/` and embeds it
- Linux, for the window: WebKitGTK 4.1 (`webkit2gtk-4.1` on Arch, `libwebkit2gtk-4.1-dev` on
  Debian/Ubuntu). Without it, build headless only:
  `cargo build --release --no-default-features`
- Windows: WebView2 (part of Windows 10/11)

```sh
cargo build --release          # target/release/rusty-mfd(.exe)
cargo test --workspace
```

Windows `.exe` from Linux/WSL (needs rustup, `clang` and
[cargo-xwin](https://github.com/rust-cross/cargo-xwin), which downloads the MSVC CRT and
Windows SDK on first use):

```sh
rustup target add x86_64-pc-windows-msvc
cargo xwin build --release --target x86_64-pc-windows-msvc
# target/x86_64-pc-windows-msvc/release/rusty-mfd.exe
```

## Development

```sh
# Generated telemetry: tour, quantum, on-foot, turret, crew, no-helmet
cargo run -- --headless --mock tour

# Record a real session (written to session-<date>_<time>.sccap, never over an older one),
# replay it later without the game (optionally from second 300 on)
cargo run -- --record session.sccap
cargo run -- --headless --replay session-2026-12-21_13-10-05.sccap --replay-skip 300

# Summarise a recording: context timeline, seats, fields per context, quantum and air traces
cargo run -p mfd-core --example inspect -- session-2026-12-21_13-10-05.sccap

# UI with hot reload against a running backend (port 2943)
cd ui && npm run dev            # http://localhost:5173/?profile=lian-li-us88v1
```

Debug builds read `ui/dist` from disk, so `npm run build` shows up without recompiling Rust.
Set `RUSTY_MFD_SKIP_UI_BUILD=1` to skip the npm step in `cargo build`, and `RUSTY_MFD_LOG=debug`
for more logging.

### Layout

| Path | Contents |
|---|---|
| `crates/mfd-core` | Game connection (SDK client), context detection, snapshots, config, profiles, keyring, mock scenarios |
| `crates/mfd-server` | Web server: embedded UI, `/ws`, `/api`, token check |
| `app` | The `rusty-mfd` binary: CLI, headless mode, Tauri window (`gui` feature) |
| `ui` | Svelte 5 UI: screens per context, explorer, settings |

### Translations

English is the source language: `ui/src/lib/i18n/en.ts` holds every UI text. A language is one
file next to it (`de.ts`, `es.ts`, `fr.ts`) with three parts:

- `messages`: the UI texts. Whatever is missing falls back to English.
- `fields`: short and long labels of the game's fields, by field id (`speed`, `hull`, …).
- `values`: texts the game sends for states (`ON`, `HAZARDOUS`, `DEPLOYED`, …).

To add one, copy `de.ts`, translate it and add it to `LOCALES` in `ui/src/lib/i18n/index.svelte.ts`.
The type check (`npx svelte-check` in `ui/`) reports any UI text that is missing. Keep the short
field labels about as short as the English ones: they sit on small buttons. Code, comments and
the server's own texts stay in English. Corrections by native speakers are welcome.

## Releasing

Releases are built by GitHub Actions ([release.yml](.github/workflows/release.yml)) from a tag,
never on a personal machine.

One-time setup:

1. Create the update signing key (keep the password):
   `npx tauri signer generate -w ~/.tauri/rusty-mfd.key` (in `ui/`, after `npm ci`).
2. Put the private key (the contents of `rusty-mfd.key`) and its password into the repository
   secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, and the public
   key (`rusty-mfd.key.pub`) into `plugins.updater.pubkey` in
   [app/tauri.conf.json](app/tauri.conf.json).
3. Back the key up somewhere safe. **If it is lost, installed copies can no longer update**;
   everybody would have to reinstall by hand.

Each release:

1. Raise `version` in `[workspace.package]` of [Cargo.toml](Cargo.toml) (the only place), commit.
2. `git tag -a v0.2.0 -m "What changed"` and `git push origin v0.2.0`. The tag message becomes
   the release notes.
3. The workflow builds Windows and Linux, signs the updates (installer, AppImage and the portable
   zip and tar.gz, each bound to the version) and creates a **draft** release with
   fixed file names, `latest.json` and `SHA256SUMS.txt`.
4. Check the draft and publish it. Only a published release reaches the installed copies.

A manual run of the workflow (*Actions › Release › Run workflow*) is a dry run: it builds the
packages as workflow artifacts without making a release.

## Data & privacy

What RustyMFD does with your data, so you know before you install it:

- **What it reads**: the telemetry stream of your own game session through the official
  telemetry service (vitals, location, vehicle state, contract, and so on; the
  [data explorer](#features) shows every field). It reads nothing else from the game or your PC; it
  only checks whether the RSI Launcher's file exists, for the button that starts it.
- **Where it goes**: only to the screens you open. The integrated web server listens on this
  computer only (`127.0.0.1`) unless you allow other devices in Setup (or with `--bind`), and
  those then need the access token. There is no cloud service, no account, no analytics and no
  telemetry of our own.
- **Update check**: at start and every six hours, RustyMFD downloads one small file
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
  and the cooldown display are derived from other values (see [Features](#features)). They are
  an aid, not a guarantee.

**Support and privacy contact**: please open an issue at
<https://github.com/Miwshera/rusty-mfd/issues>.

## Licences

**Source code**: RustyMFD's own code is under the Apache License 2.0 (see [LICENSE](LICENSE)
and [NOTICE](NOTICE)). This repository contains no code or assets of Cloud Imperium Games (only
a copy of the SDK licence in [licenses/](licenses/)); the Star Citizen SDK crates are fetched at
build time.

**Binaries** (the `rusty-mfd` executable) also contain crates of the
[Star Citizen SDK](https://github.com/cig-oss/starcitizen-sdk) (`sc-telemetry-client`,
`sc-telemetry-proto`, `sc-field-catalog`, `sc-telemetry-mock`). Those parts are licensed by
Roberts Space Industries under the *Star Citizen Developer Terms and Licence*, not under Apache
2.0: use only for free, non-commercial Star Citizen projects, and game actions only on a
deliberate player action. Anyone who passes on a binary must include that licence. Every
release package contains it as `LICENSE-StarCitizen-SDK.txt`, together with
`THIRD-PARTY-LICENSES.html` (the other crates and their licences, generated with
[cargo-about](https://github.com/EmbarkStudios/cargo-about)).

Star Citizen®, Squadron 42®, Roberts Space Industries® and Cloud Imperium® are registered
trademarks of Cloud Imperium Rights LLC. RustyMFD uses these names only to describe
compatibility and contains no Star Citizen logos or game artwork.
