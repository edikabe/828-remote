# Netzwerk und Steuerung der aktuellen MOTU 828

## Offizielle Netzwerksteuerung

Die aktuelle MOTU 828 wird über **Ethernet** mit dem Netzwerk verbunden. Laut MOTU-Dokumentation kann CueMix 5 das Interface von anderen Computern oder Mobilgeräten im selben lokalen Netzwerk aus steuern. WLAN wird vom Netzwerk bereitgestellt, mit dem diese Geräte und der Computer mit CueMix 5 verbunden sind; die 828 selbst ist per Ethernet angeschlossen.

CueMix 5 steuert Einstellungen und Mix. MOTUs Produktinformationen nennen die Verwaltung des Netzwerkzugriffs und die Möglichkeit, ein Passwort festzulegen.

## Aktuelles Programm und Reichweite des lokalen WebSockets

Der Prototyp `828-remote` verbindet sich auf dem Computer, auf dem CueMix 5 läuft, mit dessen lokalem WebSocket. Der Endpoint hat die Form `ws://127.0.0.1:1281/<seriennummer>`. Die MONITOR-Steuerung wurde lokal auf der 828 des Benutzers als funktionierend bestätigt.

Dieser Endpoint ist eine undokumentierte lokale Schnittstelle, keine offiziell von MOTU unterstützte Netzwerk-API. `127.0.0.1` bezeichnet den Computer, auf dem CueMix 5 läuft; daraus folgt weder, dass ein entfernter Client den WebSocket direkt erreichen kann, noch dass das Ändern des Hosts ausreicht. Nachrichtenformat und tatsächlich validierte Steuerungen sind im [Kommunikationsprotokoll mit dem CueMix-5-Daemon](cuemix-protocol.md) beschrieben.

## Bekannte Voraussetzungen und offene Fragen

- Die 828 muss eingeschaltet und per Ethernet mit dem lokalen Netzwerk verbunden sein.
- Der Computer mit CueMix 5 muss Netzwerkzugriff haben; drahtlose Steuergeräte sollten sich im selben Netzwerk befinden.
- CueMix 5 muss auf dem Computer installiert sein und laufen, auf dem der lokale Prototyp ausgeführt wird.
- Netzwerkerkennung und Passworteinstellungen in CueMix 5 / der Konfiguration der 828 prüfen.
- Die genaue Erkennungs- und Adressierungsmethode sowie mögliche Netzwerkeinschränkungen müssen anhand des Benutzerhandbuchs und am Gerät überprüft werden.

## Aktueller Kenntnisstand

| Thema | Status |
|---|---|
| Bedienung über CueMix 5 im lokalen Netzwerk | Von MOTU bestätigt |
| Netzwerkverbindung der 828 | Ethernet |
| Lokale Verbindung des Prototyps mit dem CueMix-5-WebSocket | Auf der 828 des Benutzers als funktionierend bestätigt |
| Direkter Fernzugriff auf den lokalen WebSocket | Nicht belegt; Netzwerkzugriff nicht voraussetzen |
| Öffentliche, von MOTU dokumentierte/unterstützte Drittanbieter-API | Keine bekannt |
| MONITOR-Steuerung über den lokalen WebSocket | ID, Schreibvorgang und Wirkung auf der 828 des Benutzers bestätigt; Details in den [Protokollnotizen](cuemix-protocol.md) |
| MIDI-CC oder anderer MIDI-Befehl für diese Steuerung | Nicht bestätigt; nicht voraussetzen |
| Genaue Erkennung, Authentifizierung und Adressierung | Im Handbuch und am Gerät zu prüfen |

## Nächste Prüfungen

1. Das [Benutzerhandbuch der 828](https://motu.com/en-us/products/828/getting-started/) und die CueMix-5-Informationen konsultieren.
2. CueMix 5 von einem Computer und einem Gerät im selben Netzwerk testen; Ethernet-Konfiguration, Erkennung und Sicherheitsoptionen dokumentieren.
3. Prüfen, ob MOTU eine Drittanbieter-Schnittstelle für CueMix 5 dokumentiert oder unterstützt.
4. Direkten Netzwerkzugriff vom ESP32 erst entwickeln, wenn Gateway, Authentifizierung und Sicherheitsmodell spezifiziert sind; den lokalen WebSocket nicht direkt freigeben.

## Offizielle Quellen

- [MOTU-828-Produktseite](https://motu.com/en-us/products/828/) — Funktionen der 828 und Netzwerksicherheit.
- [Technische Daten der MOTU 828](https://motu.com/en-us/products/828/specs/) — WLAN-Steuerung über CueMix 5 im Netzwerk und Mischfunktionen.
- [Erste Schritte und Downloads für die MOTU 828](https://motu.com/en-us/products/828/getting-started/) — Benutzerhandbuch und CueMix-5-Software.
