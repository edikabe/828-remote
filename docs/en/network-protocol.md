# Networking and Control of the Recent MOTU 828

## Official network control

The recent MOTU 828 connects to the network over **Ethernet**. MOTU's documentation says CueMix 5 can control the interface from other computers or mobile devices on the same local network. Wi-Fi is provided by the network used by those devices and the computer running CueMix 5; the 828 itself is connected over Ethernet.

CueMix 5 controls the settings and mixing. MOTU's product information mentions network access management and the ability to set a password.

## Current program and scope of the local WebSocket

The `828-remote` prototype connects to the local WebSocket used by CueMix 5 on the computer where the application runs. The endpoint has the form `ws://127.0.0.1:1281/<serial-number>`. The MONITOR control has been confirmed working locally on the user's 828.

This endpoint is an undocumented local interface, not a network API officially supported by MOTU. `127.0.0.1` refers to the machine running CueMix 5; it does not prove that a remote client can reach the WebSocket directly, or that changing the host is sufficient. The message format and controls actually validated are described in [Communication Protocol with the CueMix 5 Daemon](cuemix-protocol.md).

## Identified prerequisites and open questions

- The 828 must be powered and connected to the local network over Ethernet.
- The computer hosting/running CueMix 5 must have network access; wireless control devices should be on the same network.
- CueMix 5 must be installed and running on the computer executing the local prototype.
- Check network discovery and password settings in CueMix 5 / the 828 configuration.
- The exact discovery and addressing method, along with any network restrictions, still needs verification using the user guide and the device.

## Current knowledge

| Topic | Status |
|---|---|
| Operator control through CueMix 5 over the local network | Confirmed by MOTU |
| 828 network connection | Ethernet |
| Local prototype connection to CueMix 5 WebSocket | Confirmed working on the user's 828 |
| Direct remote access to the local WebSocket | Not established; do not assume it is accessible over the network |
| Public third-party API documented/supported by MOTU | None identified |
| MONITOR control through the local WebSocket | ID, write, and effect confirmed on the user's 828; details in the [protocol notes](cuemix-protocol.md) |
| MIDI CC or other MIDI command for MONITOR control | Not confirmed; do not assume |
| Exact discovery, authentication, and addressing | To be verified in the guide and on the device |

## Next checks

1. Consult the [828 user guide](https://motu.com/en-us/products/828/getting-started/) and CueMix 5 information.
2. Test CueMix 5 from a computer and a device on the same network; record Ethernet configuration, discovery, and security options.
3. Check whether MOTU documents or supports a third-party interface for CueMix 5.
4. Develop direct network access from the ESP32 only after specifying a gateway, authentication, and security model; do not expose the local WebSocket directly.

## Official sources

- [MOTU 828 product page](https://motu.com/en-us/products/828/) — 828 features and network security.
- [MOTU 828 specifications](https://motu.com/en-us/products/828/specs/) — Wi-Fi control through CueMix 5 over the network and mixing features.
- [MOTU 828 getting started and downloads](https://motu.com/en-us/products/828/getting-started/) — user guide and CueMix 5 software.
