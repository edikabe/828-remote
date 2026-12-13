# Communication Protocol with the CueMix 5 Daemon

## Scope

`828-remote` does not communicate directly with the MOTU 828. It connects to the local WebSocket service (daemon) used by CueMix 5, which relays settings to the interface. The prototype uses an endpoint of the form `ws://127.0.0.1:1281/<serial-number>`; the serial number is a routing parameter, not an authentication secret.

MOTU documents controlling the 828 with CueMix 5 over the local network, but publishes no specification for this local WebSocket or its binary frames. The loopback endpoint does not prove that a remote client can reach the service. The prototype should therefore run on the computer where CueMix 5 is running; using a remote host remains to be verified.

## Observed messages

Observed binary messages use a four-byte parameter ID. A simple write has this form:

```text
[parameter ID (4 bytes)] [00] [payload size (1 byte)] [value]
```

For MONITOR trim, the prototype sends a one-byte value:

```text
13 93 00 00 00 01 <trim>
```

Parameter events recognized by the program are five bytes: the four-byte ID followed by a one-byte value. This format is observed and implemented for the parameters used by the prototype; it is not a general grammar officially published by MOTU.

## Parameters currently used

| Parameter | ID | Encoding / state | Validation |
|---|---|---|---|
| MONITOR trim | `13930000` | One-byte value, bounded to 0–100; lower trim means louder output | Confirmed working by the user on their 828 |
| MONITOR mono/stereo | `139a0000` | Binary value observed in the event; toggling is allowed only when state is known | ID confirmed by the user; polarity and hardware effect still need verification |
| MONITOR mute | `139b0000` | Binary value observed in the event; toggling is allowed only when state is known | ID, polarity, and hardware effect still need verification |
| Headphones #1 trim | `1388000f`, `1388000b` | Both IDs are written with the same 0–100 trim, following CueMix-Bridge's two `PHONES 1` mappings | Bridge-derived candidates; relationship between IDs and hardware behavior are not verified on the user's 828 |
| Headphones #1 mute | `0404000a` | Binary state 0/1; writes this ID plus `00 01` and 0/1 only when state is known; Bridge labels it `HP1 MUTE` (`type: 1`) | User trace captured `01` then `00` during two CueMix toggles; effect of app-side writes remains untested |
| Headphones #2 trim | `1388000d`, `13880009` | App writes both candidate IDs with the same 0–100 trim, following CueMix-Bridge's two `PHONES 2` mappings | Community-derived candidates; which IDs/events are used and whether both writes are required remain unverified on the user's 828 |
| Headphones #2 mute | `0404000c` | Binary state 0/1; app writes this ID plus `00 01` and 0/1 only when state is known | User trace captured `01` then `00` while toggling HP2 mute; app-side writes remain untested |
| Headphones #2 mono/stereo | — | No mapping found in the inspected CueMix-Bridge CueMix 5 configuration; UI marks it `N/A` and sends no command | Not confirmed absent on hardware |
| `PHONES MIXES` faders | `03f801cc`, `03f80224` | CueMix-Bridge labels both `16A-IN HEADPHONES`; handled as 8-byte hi-res fader parameters, not mute buttons | No alternate mute ID is identified by these entries |
| Headphones #1 mono/stereo | — | The user confirms this output has no mono control; UI shows `N/A` and sends no command | Confirmed by the user; CueMix-Bridge also has no HP1 mono mapping |

## Capturing unknown parameter events

Run `mise run control -- trace` with CueMix 5 open to passively print every received binary frame as hexadecimal; it sends no CueMix parameter writes. For a filtered view, use `mise run control -- trace --events`: it prints every five-byte frame as a parameter-event candidate (`4-byte ID + 1-byte value`), labels known IDs, and leaves unknown IDs visible. Frames of other lengths are hidden; this is a heuristic based on observed traffic, not an official MOTU specification. Use `trace --raw` (or plain `trace`) to inspect all frames. For example, clicking the Headphones #1 mute emitted `04 04 00 0a 01` and `04 04 00 0a 00` on the user's 828. Trace is not a transparent proxy and cannot see traffic CueMix does not broadcast to connected clients; if a desired event is absent, a proxy or packet capture in the actual CueMix-to-service path may be needed.

The program displays `dB = -trim`. The user empirically verified this relationship for MONITOR in CueMix 5; it is not an official conversion published by MOTU. CueMix-Bridge labels two trim IDs each as `PHONES 1` and `PHONES 2`, but does not document the relationship between the paired IDs or confirm that the MONITOR dB mapping applies to either headphone output; both headphone readouts are provisional and marked with a leading `~` in the UI.

IDs, encoders, and decoders are centralized in `src/protocol.rs`. Control intents are defined separately in `src/command.rs`, without CueMix IDs or bytes.

## Limitations and precautions

- The WebSocket and binary format are not officially documented, may change, and are not guaranteed to be compatible across CueMix 5 versions or MOTU models.
- A local service does not imply network accessibility. Do not expose this WebSocket directly to the internet or an untrusted network.
- Discovery, authentication, permissions, version negotiation, and a general initial-state query are not specified here.
- Mute and MONO toggles require a known state; the program refuses to guess. HP1 mute ID `0404000a` and HP2 mute ID `0404000c` were captured in the user's trace; the app tracks both, but app-side mute writes have not yet been tested on the 828.
- CueMix-Bridge's `PHONES MIXES` section lists `03f801cc` and `03f80224` as 16A-IN HEADPHONES faders, not mute controls. No alternative HP1 mute ID was found in the inspected CueMix 5 mapping.
- The user confirms Headphones #1 has no mono control; the program marks it unavailable instead of reusing the MONITOR mono ID. No HP2 mono mapping was found in the inspected CueMix-Bridge configuration; this is not proof that no such control exists on the device.
- HP1 trim IDs `1388000f`/`1388000b` and HP2 trim IDs `1388000d`/`13880009` remain community-derived candidates, not an official MOTU API. The headphone trims, paired-write behavior, and dB mapping have not been tested on the user's 828.
- Official support for network control through CueMix 5 does not guarantee support for the local WebSocket API used by this prototype.

## Community reference

- [CueMix-Bridge CueMix 5 mapping](https://github.com/RadekPilich/CueMix-Bridge/blob/a8cfa1ae8bac13f0043e082a4f0f04c53dc1df3e/config/config-cuemix5.js)

## Official references

- [MOTU 828 product page](https://motu.com/en-us/products/828/)
- [MOTU 828 specifications](https://motu.com/en-us/products/828/specs/)
- [MOTU 828 getting started and downloads](https://motu.com/en-us/products/828/getting-started/)
