# Architecture and Responsibilities

## Guiding principle

Responsibilities should remain separate: the physical remote must not know CueMix's proprietary details, and user interfaces must not construct MOTU protocol packets directly. CueMix exchanges observed so far are unofficial and should remain isolated and replaceable.

## Current state

The `828-remote` prototype is a Rust program that runs on the computer where CueMix 5 is running. It connects to CueMix's local WebSocket and provides a carousel for MONITOR, HEADPHONES #1, and HEADPHONES #2. Volume and mute are scoped to the selected output; mute is toggled only after its state is known. CueMix-Bridge's `0404000a` HP1 mute ID and `0404000c` HP2 mute ID were captured in state events on the user's 828; the app tracks both and can send writes, though app-side hardware behavior remains to be tested. The user confirms Headphones #1 has no mono control; no HP2 mono mapping is currently known, so the UI marks MONO unavailable on both headphone panels. The user confirmed both headphone trim mappings: HP1 `1388000f`/`1388000b` and HP2 `1388000d`/`13880009`, including paired writes. The headphone dB conversion remains provisional.

Code is separated by responsibility: `src/command.rs` defines the `ControlCommand` enum, control state, and synchronous `Command` trait, which applies an intent and may produce an abstract action. The CLI parser and keyboard decoder translate their triggers into the same enum; neither constructs protocol frames. `src/protocol.rs` centralizes named CueMix parameter IDs, action encoding, and event decoding. `src/main.rs` orchestrates triggers, WebSocket transport, and terminal input/events; `src/ui.rs` renders the compact, centered Ratatui output carousel; `src/preferences.rs` persists the last selected output panel. If no preference exists, the app opens MONITOR. The preference is a single output name stored as local state at `$XDG_STATE_HOME/remote-828/last-output` when `XDG_STATE_HOME` is set; otherwise macOS uses `~/Library/Application Support/remote-828/last-output`, Windows uses `%LOCALAPPDATA%\remote-828\last-output`, and other systems use `~/.local/state/remote-828/last-output`. It does not contain the device serial. A future network input can therefore call the same command layer without depending on keyboard input or the binary protocol.

The MONITOR MONO ID `139a0000` was confirmed by the user. Its hardware effect, polarity, and initial reported state still need verification; Mute ID `139b0000` is also unverified.

## Target components

### 1. Command interfaces

- **Local CLI (existing):** connection settings, one-shot commands (`up`, `down`, `mute`, `unmute`), and a compact, centered Ratatui carousel with an 828 front-panel-inspired LCD display. Its cyan partial-arc dB gauge is inspired by the 828 front-panel output dial and reflects the volume setting, not audio-meter data; a centered vertical stereo VU meter replaces the unused input/output tabs and shows live output levels on a provisional non-linear dB scale (−∞, −48, −24, −12, 0), with intentionally more display space for the higher dB ranges. MUTE/MONO state is tracked per output; headphone MUTE toggles are allowed only when the state is known, and MONO is unavailable for both headphone outputs. Presents state and errors to the user.
- **Network API (future):** receives commands from the ESP32 remote and returns useful state. It exposes stable domain operations, not CueMix IDs or protocol bytes.
- Interfaces call the control layer; they do not talk to the CueMix WebSocket directly.

### 2. Domain control

Defines transport-independent operations, for example: select an output, adjust its level, enable/disable its mute, toggle MONITOR mono/stereo, and read per-output state. This layer owns limits, semantics, and unit conversions.

The `dB = -trim` relationship is empirically confirmed for MONITOR only; applying it to either headphone output remains provisional pending hardware validation, and it is not an official MOTU rule. The UI prefixes headphone dB estimates with `~`. Unknown state must remain unknown: do not invent a state to perform a toggle (Mute or MONO).

### 3. CueMix 5 adapter (existing, to be isolated)

The only component allowed to know the CueMix WebSocket, binary IDs, packet format, and their interpretation. It decodes the observed `17 70` meter frames into relative per-output levels; the byte offsets are documented in `cuemix-protocol.md`. It translates domain operations into CueMix messages, maintains the connection, and reports events/state. It must handle missing responses, disconnections, and unrecognized values.

IDs and frames not officially documented remain confined to this adapter and are documented in `cuemix-protocol.md`. Controls not validated on hardware must be marked as such.

### 4. Gateway service (future)

Runs on the computer connected to CueMix 5. It links the network API to the control layer and therefore to the CueMix adapter. It must not become a second place where the MOTU protocol is reimplemented. Network exposure, possible authentication, and transport choice (HTTP, WebSocket, or another option) must be specified before implementation.

The current program is not yet a network proxy: it controls CueMix locally and does not relay requests from another device.

### 5. ESP32 remote (future)

Reads potentiometers and buttons, applies required hardware processing (for example, filtering and debouncing), then sends domain commands through the network API. It contains no CueMix IDs, proprietary packet logic, or CueMix parameter-conversion decisions.

## Diagram

```mermaid
flowchart LR
    CLI["Local CLI<br/>(existing)"] <--> CTRL["Domain control<br/>(to extract)"]
    CTRL <--> ADAPTER["CueMix 5 access<br/>(to isolate)"]
    ADAPTER <--> CQM["CueMix 5"]
    CQM <--> MOTU["MOTU 828"]

    ESP["ESP32 remote<br/>(future)"] <-.-> API["Network API<br/>(future)"]
    API <-.-> GW["Gateway service<br/>(future)"]
    GW <-.-> CTRL
```

Solid lines represent the current local path; dotted lines represent network components to be built. Bidirectional arrows represent commands sent to the interface and state returned to the user interfaces.

The local CLI reuses domain control and the adapter without going through the network API.

## Evolution rules

- Do not couple the ESP32 to the proprietary CueMix protocol.
- Do not make domain logic depend on keyboard keys, network transport, or CueMix bytes.
- Centralize CueMix IDs, encoders, and decoders in the adapter.
- Separate state confirmed by CueMix from state merely requested by an interface.
- Test conversions, limits, unknown states, and encodings without hardware; document hardware validation separately.
- Choose network protocol, authentication, and gateway deployment only when specifying that component.
