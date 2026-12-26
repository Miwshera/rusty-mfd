# Advanced use

Command line, headless mode, your own display profiles, and telemetry for your own tools. For
everyday use see the [user guide](guide.md).

## Command line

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

`rusty-mfd --help` lists all options. `--bind` and `--http-port` do for one run what **Setup › Other
devices** does for good.

URL parameters for browsers: `profile=<id>`, `screen=explorer|settings|pilot|…` (pin a screen),
`rate=<hz>`, `rail=top` (side of the navigation bar), `lang=de` (`en`, `es`, `fr`, `pl`;
without it: the language chosen in Setup, else the browser's own, else English).

## Headless

For computers without a graphical desktop, and for development: `--headless` runs only the web
server, with the access and port chosen in Setup. On Windows it opens a console window with the log.
On Linux the portable version needs WebKitGTK for this as well (see
[Install](../README.md#install)). Ctrl+C stops it. All settings can be changed while it runs: open
`http://127.0.0.1:2943/` in a browser on the same computer.

A profile given with `--headless --profile` applies to all browsers without `profile=` (it is not
saved; choosing a default in Setup replaces it).

## Display profiles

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

`layout`: `bar` (2.6:1 and wider), `wide`, `standard`, `portrait`. `density`: `compact`, `normal`,
`comfortable`. `touch: true` enlarges every tap target. Optional `"fill": true` makes the UI fill
the window instead of drawing a `width`×`height` canvas; the layout then follows the window's
shape, and the app window opens maximized.

## The WebSocket

For other devices and tools:

`ws://<host>:2943/ws?token=…&rate=5&fields=speed,qt_eta,health` sends JSON text messages:

- `{"type":"hello", "version", "mode", "profile", "catalog":[…]}` once: the field definitions.
- `{"type":"snapshot", "seq", "status", "context", "sub", "fields", "data", "alerts"}` up to
  `rate` times a second. `fields` maps field ids to `{text, value, max, on, level, state}`;
  `text` is formatted by the SDK's field catalog. Without changes the last one is sent again every
  5 seconds, so a longer silence means that the connection is lost. `data` holds location, contract, weapons,
  quantum progress and recent events; `alerts` the breathing alerts.

Units follow **Setup › Units** (speed in km/h, mph or m/s; temperatures in °C or °F). A client can
ask for its own with `speed=kmh|mph|ms` and `temperature=celsius|fahrenheit`; `value` and `max`
are converted too.

`GET /api/snapshot` returns the newest snapshot once; `GET /api/health` needs no token.
