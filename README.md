# RustyMFD

Star Citizen telemetry on the display you already have. A phone, a tablet or a second monitor is
enough: RustyMFD runs on your PC, and the other device only opens a page in its browser, be it an
old device or a Raspberry Pi with a screen. No app to install there, no special hardware to buy.
Dedicated displays such as the Corsair Xeneon Edge or the Lian Li 8.8" get layouts of their own.

The screens follow what you do in game: on foot, EVA, flying, driving, in a turret or at a crew
station.

**[Website with a live demo](https://miwshera.github.io/rusty-mfd/)**: try the phone, tablet and
monitor screens in your browser, without the game.

> **This project is unofficial and independent. It is neither endorsed nor supported by Roberts
> Space Industries or Cloud Imperium Games.** It is compatible with the
> [Star Citizen SDK](https://github.com/cig-oss/starcitizen-sdk), whose licence allows free,
> **non-commercial** use only. RustyMFD is and stays free: no fees, ads or paid features.
> See [Licences](#licences).

**On a phone**: on foot, flying, and while the game is closed

![Three phone screens: on foot, flying, and standby](docs/images/phone.webp)

**On a tablet**

![Tablet with navigation, controls and weapons side by side](docs/images/tablet.webp)

<details>
<summary><b>More pictures</b>: phone on its side, monitor, Corsair Xeneon Edge, Lian Li 8.8"</summary>

**Phone on its side**

![Phone on its side with values on the left and buttons on the right](docs/images/phone-landscape.webp)

**Second monitor**

![Monitor with all panels of the pilot screen](docs/images/monitor.webp)

**Touch bar** (Corsair Xeneon Edge)

![Touch bar with navigation, shields, power, flight control and weapons](docs/images/touch-bar.webp)

**Strip** (Lian Li 8.8")

![Low, wide strip with the pilot screen](docs/images/strip.webp)

</details>

The pictures show generated demo data.

## Features

- **Follows the game**: the screen changes by itself between on foot, EVA, pilot, turret, crew and
  menu. Tap a screen in the navigation bar to pin it.
- **Fits the display**: phones, tablets, touch bars, strips and ordinary monitors each get a
  layout that suits them. See [Supported displays](docs/guide.md#supported-displays).
- **Touch controls**, off until you switch them on: status indicators such as shields or
  lights become switches, with buttons for radar ping, scan, landing request, helmet, station
  modes and 34 emotes. See [Game actions](docs/guide.md#game-actions).
- **Quantum travel**: spool and calibration, then destination, progress, ETA and distance left,
  then the cooldown.
- **Breathing alerts**: a warning when the air around you is not breathable, and an alarm with
  sound when your oxygen drops in such air. The game does not report the helmet, so this is the
  next best thing for people who forget theirs.
- **Standby screen** while the game is closed: the time, the weather, the status of the RSI
  services and a button that starts the RSI Launcher.
  See [Standby screen](docs/guide.md#standby-screen).
- **Out of the way**: keeps running in the system tray while only your phone or tablet shows
  something.
- **Data explorer**: every field the game sends, live.
- **Five languages**: English, German, Spanish, French and Polish. Each device starts in its
  own language if available, otherwise in English; you can change it in Setup.
- **One-click updates**, never installed automatically. The check can be switched off.

## Install

RustyMFD runs on the PC you play on. Phones and tablets need no installation.

| System | Install | Portable |
|---|---|---|
| Windows 10/11 | [rusty-mfd-installer-windows.zip](https://github.com/Miwshera/rusty-mfd/releases/latest/download/rusty-mfd-installer-windows.zip): unpack, start the installer (no admin rights needed) | [rusty-mfd-portable-windows.zip](https://github.com/Miwshera/rusty-mfd/releases/latest/download/rusty-mfd-portable-windows.zip): unpack, start `rusty-mfd.exe` |
| Linux x86_64 | [rusty-mfd-installer-linux.AppImage](https://github.com/Miwshera/rusty-mfd/releases/latest/download/rusty-mfd-installer-linux.AppImage): `chmod +x`, then start | [rusty-mfd-portable-linux.tar.gz](https://github.com/Miwshera/rusty-mfd/releases/latest/download/rusty-mfd-portable-linux.tar.gz): unpack, start `rusty-mfd` |

The links always point to the latest release. All versions and release notes are under
[Releases](https://github.com/Miwshera/rusty-mfd/releases). RustyMFD notifies you about new versions
and updates itself when you click *Update now*; a portable copy needs write access to its folder.

**Before you install**: RustyMFD reads the telemetry of your own game session and shows it on the
screens you open. There is no account, no cloud and no tracking. What it does with your data, and
its limitations, are described in [Data & privacy](PRIVACY.md).

<details>
<summary><b>Windows warns about the download</b> (SmartScreen)</summary>

The Windows builds are not code-signed (see [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md)), so
Windows may warn *"Windows protected your PC"* when you start a new download. Click **More info**,
then **Run anyway**. To be sure that you have the genuine file, compare its SHA-256
(`Get-FileHash rusty-mfd-installer-windows.zip` in PowerShell) with `SHA256SUMS.txt` of the same
release.

</details>

<details>
<summary><b>Linux</b>: choosing a package, and what the portable version needs</summary>

Choose the AppImage if you are unsure; it bundles WebKitGTK and the tray library. The portable
version uses your system's libraries and will not start without WebKitGTK 4.1, not even with
`--headless`. Both need glibc 2.35 or newer (for example Ubuntu 22.04, Debian 12).

| For the portable version | Arch | Debian/Ubuntu | Fedora |
|---|---|---|---|
| WebKitGTK (required) | `webkit2gtk-4.1` | `libwebkit2gtk-4.1-0` | `webkit2gtk4.1` |
| Tray icon | `libayatana-appindicator` | `libayatana-appindicator3-1` | `libayatana-appindicator-gtk3` |
| Alarm sounds | `gst-plugins-good` | `gstreamer1.0-plugins-good` | `gstreamer1-plugins-good` |

</details>

## Set up the game

1. In Star Citizen, open **Options › Comms, FOIP, VR & Head Tracking** and set
   **Game Telemetry** to **Yes**.
2. Click **Game Telemetry Passphrase** to copy the passphrase.
3. Start RustyMFD, open **Setup** and paste the passphrase. Tick *Remember* to keep it in the
   OS keyring (Windows Credential Manager, Secret Service on Linux). It is never written to the
   config file.

## Use your phone or tablet

1. While the game is closed, press **Connect device** on RustyMFD's standby screen, then *Allow access*.
   If the firewall asks, allow RustyMFD in private networks.
2. Scan the QR code with the camera of your phone or tablet. Both devices must be in the same network.
   At any time, also while you play, you find the same under **Setup › Other devices**.
3. The page opens in your browser and adapts to the screen automatically. You can hide RustyMFD's window
   in the system tray and play on.

> [!IMPORTANT]
> The QR code and the link contain your access token: do not show them in a stream. The local
> connection is not encrypted, so use this only on a network you trust.

More details, such as keeping the screen on:
[Phones, tablets and other PCs](docs/guide.md#phones-tablets-and-other-pcs).

<details>
<summary><b>Running RustyMFD on a separate PC</b></summary>

For example on a laptop with a touch screen: set **Local Services Access** to **External** in the
game and start RustyMFD with `--game <gaming-pc-ip>:2942`. The game's connection is not encrypted:
use this only on a network you trust.

</details>

## Documentation

- [User guide](docs/guide.md): other devices, displays, fullscreen, autostart, system tray, standby
  screen, game actions
- [Advanced use](docs/advanced.md): command line, headless mode, your own display profiles, WebSocket
  for other tools
- [Data & privacy](PRIVACY.md)
- [Development](docs/development.md): building, mock data and recordings, translations
- [Releasing](docs/releasing.md) and [code signing](CODE_SIGNING_POLICY.md)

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
