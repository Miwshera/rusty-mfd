# Development

Releases are described in [Releasing](releasing.md).

## Build

Prerequisites:

- Rust 1.90 or later
- `protoc` (Protocol Buffers compiler), needed by the SDK
- Node.js 20.19, 22.12 or later with npm: `cargo build` builds the UI in `ui/` and embeds it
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

## Run and debug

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

## Layout

| Path | Contents |
|---|---|
| `crates/mfd-core` | Game connection (SDK client), context detection, snapshots, config, profiles, keyring, mock scenarios |
| `crates/mfd-server` | Web server: embedded UI, `/ws`, `/api`, token check |
| `app` | The `rusty-mfd` binary: CLI, headless mode, Tauri window (`gui` feature) |
| `ui` | Svelte 5 UI: screens per context, explorer, settings |
| `site` | The [website](https://miwshera.github.io/rusty-mfd/); its live demo is `ui` with generated data |

## Website

```sh
cd ui && npm ci && cd ..        # once
sh site/build.sh                # target/site
python3 -m http.server -d target/site 8000
```

Every push to `main` builds and publishes it (`.github/workflows/pages.yml`).

`site/index.html` and `site/try.html` are the English source; `site/translations.json` has every text
in the other languages, side by side. After a change of an English text, change its entry there too:
the build stops when a translation is missing.

The pictures `site/images/*-small.webp` are smaller versions for small screens. After a new screenshot,
make them again: `ffmpeg -i in.webp -vf scale=720:-2 -quality 82 out-small.webp` (the phone: 480).

## Translations

English is the source language: `ui/src/lib/i18n/en.ts` holds every UI text. A language is one
file next to it (`de.ts`, `es.ts`, `fr.ts`, `pl.ts`) with three parts:

- `messages`: the UI texts. Whatever is missing falls back to English.
- `fields`: short and long labels of the game's fields, by field id (`speed`, `hull`, …).
- `values`: texts the game sends for states (`ON`, `HAZARDOUS`, `DEPLOYED`, …).

To add one, copy `de.ts`, translate it and add it to `LOCALES` in `ui/src/lib/i18n/index.svelte.ts`.
The type check (`npx svelte-check` in `ui/`) reports any UI text that is missing. Keep the short
field labels about as short as the English ones: they sit on small buttons. Code, comments and
the server's own texts stay in English. Corrections by native speakers are welcome.
