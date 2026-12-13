# TODO

## Open tasks

- [x] Document the local communication protocol with CueMix 5: [protocol notes](cuemix-protocol.md).
- [x] Allow the host, port, and device serial to be configured with CLI options or environment variables.
- [x] Add an interactive keyboard mode with MONITOR level display and a 3 dB step using Shift+Arrow.
- [x] Replace the one-line status with a compact, centered Ratatui output carousel for MONITOR and HEADPHONES #1, with an 828 front-panel-inspired LCD display and cyan partial-arc dB gauge for the volume setting (not an audio meter), per-output MUTE tracking (`0404000a` confirmed by trace on HP1), and MONITOR MONO; HP1 MUTE toggling requires a known state, and that output has no MONO control.
- [x] Empirically verify the MONITOR conversion used by the program: trim 0–100 displayed as 0 to −100 dB (user-reported mapping, unofficial).
- [x] Add `mute` / `unmute` commands and the interactive `m` key for MONITOR mute.
- [ ] Verify the polarity, initial state, and actual effect of Mute ID `139b0000` on the 828.
- [ ] Verify Headphones #1 trim IDs `1388000f` / `1388000b`, whether both writes are required, and the `dB = -trim` mapping on hardware.
- [x] Confirm Headphones #1 mute ID `0404000a` from trace; two CueMix mute toggles emitted state values `01` then `00`.
- [ ] Test the app's `m` mute writes on the 828 and confirm their audible effect and ON/OFF polarity.
- [x] Add the MONITOR mono/stereo toggle (`toggle-mono` / `o` key), requiring a known initial state.
- [x] Confirm MONITOR MONO ID `139a0000` (user confirmation).
- [ ] Verify the polarity, hardware effect, and initial state of MONITOR MONO `139a0000` on the 828 (the ID itself is confirmed).
- [x] Confirm with the user that Headphones #1 has no MONO control; the UI marks it `N/A` and sends no command.
- [x] Add the passive `trace` command to log incoming WebSocket binary frames as hex.
- [x] Add opt-in `trace --events` filtering for five-byte parameter-event candidates, preserving unknown IDs and the raw trace mode.
- [x] Use `trace` while toggling Headphones #1 mute; the event was broadcast to the passive client, so no proxy was needed to identify the ID.

- [x] Identify the official network-control path: CueMix 5 over the local network, with the 828 connected by Ethernet (see [network notes](network-protocol.md)).
- [ ] Read the user guide and verify exact prerequisites on the 828: network discovery, addressing, and security/password.
- [x] Test `up` / `down` commands with CueMix 5 on the 828; the user confirmed MONITOR volume control works.
- [ ] Determine whether MOTU offers a supported third-party API; otherwise document the risks of using CueMix 5's undocumented local WebSocket.
- [x] Validate MONITOR ID `13930000`, message/value format, and actual effect on monitor outputs on the 828 (user confirmation).
- [x] Choose Rust for the control program.
- [x] Create a first local Rust CLI with `up` and `down` commands (build and hardware test confirmed).
- [ ] Define the physical remote specifications: ESP32, potentiometers, buttons, and 3D-printed enclosure.
