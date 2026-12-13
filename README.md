# 828-remote — network remote for the MOTU 828

**Languages:** English · [Français](docs/fr/README.md) · [Español](docs/es/README.md) · [Deutsch](docs/de/README.md)

<p align="center">
  <img src="https://cdn-data.motu.com/django_prod/filer_public/47/c7/47c7aa30-d21f-4d4f-954f-8c663ecf3644/828-hero-on-black-bkgnd2.jpg" width="800" alt="MOTU 828 audio interface">
</p>
<p align="center"><sub>Official product image: <a href="https://motu.com/en-us/products/828/">MOTU 828 product page</a></sub></p>

## Overview

This project aims to build a remote control for the recent (2024) MOTU 828, not the older model. The long-term goal is to control the audio interface over a network.

## Acknowledgements

A big thank-you to the community project [CueMix-Bridge](https://github.com/RadekPilich/CueMix-Bridge). Its code provided valuable information about the CueMix protocol and message formats. CueMix-Bridge is unofficial, and MOTU does not document or guarantee this protocol. See the [CueMix 5 protocol notes](docs/en/cuemix-protocol.md) for technical details and limitations.

## First step: local Rust prototype

The **828-remote** program connects to CueMix 5's WebSocket. The Cargo package is named `remote-828` because Rust package names cannot start with a digit. With no command, it opens a compact, centered Ratatui output carousel for MONITOR, HEADPHONES #1, and HEADPHONES #2, with a cyan partial-arc dB gauge inspired by the 828 front-panel output dial. The arc shows the volume setting; a centered vertical stereo VU meter replaces the unused input/output tabs and shows live levels on a provisional non-linear dB scale (−∞, −48, −24, −12, 0), with intentionally more display space for the higher dB ranges. Mute/Mono status is specific to the selected output. Use ←/→ to cycle through outputs; ↑/↓ adjusts the selected output when its trim is known; HP1 and HP2 use their confirmed trim mappings, `m` toggles mute for the selected output when its state is known, and `o` toggles MONITOR mono/stereo. The UI marks MONO unavailable on both headphone outputs: HP1's lack of mono control is user-confirmed, and no HP2 mono mapping is currently known. Holding ↑/↓ accelerates in 250 ms repeats after the terminal reports key repeat, reaching 2/3/5 dB steps after 1/3/5 seconds; Shift+↑/↓ adjusts by 3 dB. Press `q` or Esc to quit. The app remembers the last selected panel and restores it on the next launch; the first launch defaults to MONITOR. If CueMix has not reported an output's initial state, the panel shows `— dB` or `?`; volume adjustments and mute toggles wait for known state, while explicit `mute`/`unmute` commands remain force commands.

The `dB = -trim` mapping was empirically confirmed by the user for MONITOR on their 828. The headphone readouts use it provisionally and prefix their dB values with `~`: The user confirmed the HP1 trim IDs `1388000f`/`1388000b` and HP2 IDs `1388000d`/`13880009`, including paired writes. The headphone dB relationship remains provisional. These are observations, not an official MOTU protocol specification.

```sh
mise install
mise run build
mise run control --
mise run control -- interactive
mise run control -- trace
mise run control -- trace --events
```

## Runtime language

The interface and command-line messages support English, French, Spanish, and German (English is the fallback). Language is autodetected using `LC_ALL`, then `LC_MESSAGES`, then `LANG`; locale suffixes such as `fr_CA.UTF-8` are normalized. On first startup, the app creates `~/.config/remote-828.toml` with the language setting commented out, so system autodetection remains active. Existing `remote-28.toml` files are renamed automatically if the new file does not exist. To force a language, uncomment `language = "fr"` or set it to `en`, `es`, or `de`. A missing or unsupported setting leaves autodetection in effect.

In the panel picker, press Space to toggle outputs, Enter to save the selection, and Esc to cancel. The selected outputs are stored in the same config file, and arrow-key navigation cycles only through them. At least one output must remain enabled. The equivalent config setting is `outputs = ["monitor", "headphones1"]`; valid identifiers are `monitor`, `headphones1`, and `headphones2`.

Press `t` to open the color-theme picker. Use ↑/↓ to preview MOTU Midnight, Dracula, Nord, Gruvbox Dark, and Tokyo Night on the full interface; Enter saves the selection as `theme = "nord"` in `~/.config/remote-828.toml`, while Esc cancels.

## Live protocol trace

Run `mise run control -- trace` to connect as a passive WebSocket client. Trace does not write CueMix parameters or sit between CueMix and the service. By default it prints every received binary frame in hexadecimal; `--raw` explicitly selects this view. For a quieter live view, use `mise run control -- trace --events`: it prints five-byte parameter-event candidates (`4-byte ID + 1-byte value`), labels known IDs, and keeps unknown IDs visible. Other frame lengths are hidden in this mode. This is a heuristic for the observed protocol, not an official MOTU specification; use raw mode to inspect everything.

On this 828, clicking the Headphones #1 mute twice produced these five-byte state events:

```text
04 04 00 0a 01
04 04 00 0a 00
```

The user also captured these events while toggling Headphones #2 mute:

```text
04 04 00 0c 01
04 04 00 0c 00
```

This confirms the HP1 mute parameter ID `0404000a` and the observed state values on this device. The app tracks the state and can send writes, though app-side mute effects still need hardware testing. The user also captured HP2 mute events `0404000c` with values `01` then `00`; this matches CueMix-Bridge's `HP2 MUTE` mapping, and the app tracks it. The filtered view now labels it:

```text
RX EVENT HEADPHONES #2 MUTE [0404000c] = 0x01
```

The filtered view also labels `0404000a` as `HEADPHONES #1 MUTE` and preserves unknown five-byte IDs for discovery:

```text
RX EVENT HEADPHONES #1 MUTE [0404000a] = 0x01
```

The user confirmed the Headphones #1 trim IDs `1388000f`/`1388000b` and Headphones #2 trim IDs `1388000d`/`13880009`, including paired writes. The user confirms HP1 has no mono control; no HP2 mono mapping is currently known. HP2 mute writes from the app also still need a hardware test. The user confirmed the MONITOR MONO ID `139a0000`, but its hardware effect/polarity and the MONITOR mute ID `139b0000` remain unverified. One-shot `mute`/`unmute` and `toggle-mono` still target MONITOR; one-shot `up` and `down` are also available.

The example device serial is the fictional placeholder `828E0000XX`; replace it with your own serial using `--serial` or `MOTU_SERIAL`. The application defaults to `127.0.0.1:1281`:

```sh
mise run control -- --host 192.168.1.20 --port 1281 --serial 828E0000XX interactive
mise run control -- --host 127.0.0.1 --port 1281 --serial 828E0000XX up
mise run control -- mute
mise run control -- unmute
mise run control -- toggle-mono
```

Connection settings can be supplied through environment variables:

```sh
export MOTU_HOST=127.0.0.1
export MOTU_PORT=1281
export MOTU_SERIAL=828E0000XX
mise run control -- up
```

Replace the fictional serial with your own. `MOTU_HOST`, `MOTU_PORT`, and `MOTU_SERIAL` are used unless overridden by the corresponding CLI options. Alternatively, `MOTU_WS_URL='ws://127.0.0.1:1281/828E0000XX'` overrides the complete URL (including CLI connection options). For help, run `mise run control -- --help`.

The MONITOR control and the `up`/`down` commands have been confirmed working by the user on their 828. Other CueMix parameters have not yet been validated. See the [CueMix 5 communication protocol](docs/en/cuemix-protocol.md).

## Long-term goal

Build a physical remote with components such as:

- an ESP32;
- potentiometers and buttons;
- a 3D-printed enclosure (PLA or another material).

## Documentation

- [Architecture and component responsibilities](docs/en/architecture.md)
- [CueMix 5 communication protocol](docs/en/cuemix-protocol.md)
- [Network protocol notes](docs/en/network-protocol.md)
- [Project issues](https://github.com/edikabe/828-remote/issues)

Project specifications and decisions will be recorded in Markdown files as the project evolves.
