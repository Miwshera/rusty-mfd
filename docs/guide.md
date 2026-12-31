# User guide

How to use RustyMFD on the displays you have. Installing it and connecting it to the game is in the
[README](../README.md); command line, headless mode, your own display profiles and the WebSocket
are in [Advanced use](advanced.md).

- [Phones, tablets and other PCs](#phones-tablets-and-other-pcs)
- [Supported displays](#supported-displays)
- [Screens and navigation bar](#screens-and-navigation-bar)
- [Window and fullscreen](#window-and-fullscreen)
- [Start with the computer](#start-with-the-computer)
- [In the system tray](#in-the-system-tray)
- [Standby screen](#standby-screen)
- [Game actions](#game-actions)

## Phones, tablets and other PCs

The quick way: while the game is closed, press **Connect device** on the standby screen. The first
time, press *Allow access*; then scan the QR code with the camera of your phone or tablet. If the
computer is in several networks, the home network is preselected; choose another one below the code.

At any time: tick **Setup › Other devices › Allow access from other devices** and press *Apply*. The same place
sets the port of the web server (default 2943). Both apply at once, without a restart, and stay for
the next start; open pages follow to a new port by themselves. The app window keeps working next to
the other devices. Only the computer that runs RustyMFD can change this. The system's firewall may
ask whether to allow RustyMFD: allow it in private networks.

If the port is taken when the app window starts, RustyMFD uses a free one for this computer only,
and Setup asks you to choose another.

**Setup › Other devices** lists the addresses, one for each network of the computer (a VPN has its
own). Press *Show QR code* and scan it with the camera of your phone or tablet, or *Show link* to
type or copy the address, for example `http://192.168.1.20:2943/?token=…`. Both contain the token,
so they stay hidden until you press the button: do not show them in a stream. The log shows the
links as well. If somebody saw the token, *New token* replaces it: all other devices are disconnected
at once and have to scan the new code. The browser stores the token after the first visit. Requests to `127.0.0.1`/`localhost` from the computer that runs
RustyMFD need no token.

Phones and tablets fit the screens to themselves. Phones and 7" touch displays have screens of their
own: a few large values and the buttons, everything else under **More**. Turn the phone as you like:
upright the buttons stand below the values, on its side beside them. Tablets show all of a situation
on one page, in columns, on their side and upright; their panels can be arranged. Other browsers
without `profile=` use the default profile chosen in **Setup**.

### Keep the screen on

While the game sends data, RustyMFD keeps the screen of Android phones
and tablets on (Chrome and browsers based on it; switch in **Setup › Display**). On iPhone and
iPad this is not possible over HTTP: set *Auto-Lock* to *Never* while you play.
RustyMFD's own window has the same switch, off by default: it keeps the computer's display on, and
the computer from locking itself, while the game is connected and the window is visible.

### Without the browser's bars

On Android phones and tablets, press the fullscreen button in the
navigation bar. The browser ends fullscreen on every reload; the next tap brings it back. "Add to
Home screen" gives you an icon, but Android opens it in the browser, because the page comes over
HTTP. On iPhone and iPad, *Share › Add to Home Screen* opens RustyMFD without the bars.

## Supported displays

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

The default profile *Auto adjust* fills the window and arranges the panels for its shape. There are
fixed profiles for dedicated displays, chosen in **Setup › Display**, and you can
[define your own](advanced.md#display-profiles).

## Screens and navigation bar

The screens change with the situation in the game, with a short delay so that they do not flicker.
Tap one in the navigation bar to pin it. The bar sits on top, at the bottom or at a side,
chosen per device in **Setup › This device**. The **Debug strip** there adds one line with frame
rates, ping, server and shard, while the game sends its debug statistics.

**Data** lists every field the game sends, live and grouped by sub-frame. Use it to see what the
game offers in each situation.

## Window and fullscreen

The window opens on the monitor given with `--monitor <index|name>`, else on one whose resolution
matches the profile, else where it was last closed, else on the primary monitor. For a dedicated
display, tick **Setup › Display › Fullscreen without frame** (or press F11 in the window, or start
with `--fullscreen`): the window fills its monitor, also at the next start. If the taskbar covers
it, also tick **Always in front**. Other windows on that monitor then stay behind RustyMFD, so do
not use it on the monitor you play on. On Linux it depends on the desktop: Wayland desktops often
ignore it.

In fullscreen, **The game stays active when you tap** (*Setup › Display*) is on: tapping a control
leaves mouse and keyboard with the game. Only Setup and the filter on the Data screen take them,
because you can type there.

## Start with the computer

Tick **Setup › Start & close › Start with the computer** in the app window. RustyMFD then starts
when you log in and opens on the same monitor as before; if that display turns up a little later,
the window moves there. On Windows this is an entry for your user, also listed in the Task Manager
under startup apps, which the uninstaller removes; on Linux it is
`~/.config/autostart/rusty-mfd.desktop`. If you use the portable version, switch this off before you
delete the folder. After moving the folder, start RustyMFD once by hand to correct the entry.

## In the system tray

RustyMFD can keep running without its window, for example when you only use a tablet or phone. The
first time you close the window it asks whether to keep running in the system tray or to quit, and
remembers the answer. **Setup › Start & close** changes it, and can start RustyMFD minimized in
the tray (or start it with `--minimized`). Click the tray icon, or start RustyMFD again, to get
the window back; to quit, right-click the icon.

On Linux this needs a desktop with a system tray (GNOME: the AppIndicator extension) and
`libayatana-appindicator`. Without them, closing the window quits RustyMFD.

## Standby screen

![Standby screen with the time, the weather and the status of the RSI services](images/standby.webp)

While the game sends no telemetry, RustyMFD shows the state of the connection, the local time and,
if you want it, the weather. Set it up in **Setup › Standby screen**:

- **Place for the weather**: a city, a postcode or coordinates (`52.52,13.41`). Setup shows which
  place [wttr.in](https://wttr.in) found. Without a place the weather is off and nothing is sent.
- **Status of the RSI services**: an indicator for each service on
  [RSI's status page](https://status.robertsspaceindustries.com): green available, yellow degraded,
  orange partial outage, red outage, blue maintenance, gray if there is no answer. The names of open
  incidents appear beside the title. You can switch it off.
- **Path of the RSI Launcher**: RustyMFD looks in the usual place, on Windows
  `C:\Program Files\Roberts Space Industries\RSI Launcher\RSI Launcher.exe`, on Linux the start
  script of the [LUG Helper](https://github.com/starcitizen-lug/lug-helper),
  `~/Games/star-citizen/sc-launch.sh`. If yours is elsewhere, enter the path of the program (on
  Linux: of an executable script). Only the computer that runs RustyMFD can change it.

The launcher starts only when you press the button, on that computer, also from a tablet or phone
with access. RustyMFD does nothing else with it: no arguments, no login, no automatic start.

## Game actions

RustyMFD can trigger game actions from touch controls: status indicators with a matching toggle
become switches (a short bar on their bottom edge), other actions get buttons of their own, and the
on-foot screen gets character actions and emotes. Off by default.

Under **Setup › Favourite emotes** you pick the up to six emotes that stand first, for all devices.

1. In Star Citizen set **Game Telemetry Actions** to **Yes** (in the same options as *Game Telemetry*).
2. In RustyMFD open **Setup › Game actions** and tick *Allow game actions*. This works only on
   the computer that runs RustyMFD, not from another device.

`rusty-mfd --list-actions` prints what the game currently allows. RustyMFD offers only a fixed
selection of them, checked by its server: nothing that destroys, ejects or dumps cargo
(self-destruct, eject, emergency exit, jettison) and no device settings (VR, head tracking, FOIP). A
control acts when your finger comes up on it, however short the tap was. A slip of a few pixels over
the edge still counts, sliding further off does nothing; while panels are being arranged, nothing
acts. While game actions are on, every device with the access token can trigger them: share RustyMFD
only on a network you trust.
