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
| Headphones #1 mute | `0404000a` | Binary candidate: 1 = ON, 0 = OFF; toggling is allowed only when state is known | Labeled `HP1 MUTE` in CueMix-Bridge; hardware behavior is not verified on the user's 828 |
| Headphones #1 mono/stereo | — | No mapping found in the inspected CueMix-Bridge config; UI shows `N/A` and sends no command | Unsupported until a parameter ID is identified |

The program displays `dB = -trim`. The user empirically verified this relationship for MONITOR in CueMix 5; it is not an official conversion published by MOTU. CueMix-Bridge labels both headphone trim IDs `PHONES 1`, but does not document their relationship or confirm that the MONITOR dB mapping applies to Headphones #1; the headphone readout is provisional.

IDs, encoders, and decoders are centralized in `src/protocol.rs`. Control intents are defined separately in `src/command.rs`, without CueMix IDs or bytes.

## Limitations and precautions

- The WebSocket and binary format are not officially documented, may change, and are not guaranteed to be compatible across CueMix 5 versions or MOTU models.
- A local service does not imply network accessibility. Do not expose this WebSocket directly to the internet or an untrusted network.
- Discovery, authentication, permissions, version negotiation, and a general initial-state query are not specified here.
- Mute and MONO toggles require a known state; the program refuses to guess. Mute state is tracked independently for MONITOR and Headphones #1. The inspected CueMix-Bridge mapping contains no Headphones #1 mono/stereo parameter, so the program marks it unavailable instead of reusing the MONITOR mono ID.
- The Headphones #1 trim/mute IDs are community-derived candidates, not an official MOTU API, and have not yet been tested on the user's 828.
- Official support for network control through CueMix 5 does not guarantee support for the local WebSocket API used by this prototype.

## Community reference

- [CueMix-Bridge CueMix 5 mapping](https://github.com/RadekPilich/CueMix-Bridge/blob/a8cfa1ae8bac13f0043e082a4f0f04c53dc1df3e/config/config-cuemix5.js)

## Official references

- [MOTU 828 product page](https://motu.com/en-us/products/828/)
- [MOTU 828 specifications](https://motu.com/en-us/products/828/specs/)
- [MOTU 828 getting started and downloads](https://motu.com/en-us/products/828/getting-started/)
