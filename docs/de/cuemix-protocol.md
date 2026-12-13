# Kommunikationsprotokoll mit dem CueMix-5-Daemon

## Umfang

`828-remote` kommuniziert nicht direkt mit der MOTU 828. Es verbindet sich mit dem lokalen WebSocket-Dienst (Daemon), den CueMix 5 verwendet und der Einstellungen an das Interface weiterleitet. Der Endpoint des Prototyps hat die Form `ws://127.0.0.1:1281/<seriennummer>`; die Seriennummer dient als Routingparameter und ist kein Authentifizierungsgeheimnis.

MOTU dokumentiert die Steuerung der 828 mit CueMix 5 über das lokale Netzwerk, veröffentlicht jedoch keine Spezifikation für diesen lokalen WebSocket oder seine Binärframes. Der Loopback-Endpoint beweist nicht, dass ein entfernter Client den Dienst erreichen kann. Der Prototyp sollte daher auf dem Computer laufen, auf dem CueMix 5 ausgeführt wird; die Verwendung eines entfernten Hosts muss noch geprüft werden.

## Beobachtete Nachrichten

Die beobachteten Binärnachrichten verwenden eine vier Byte lange Parameter-ID. Ein einfacher Schreibvorgang hat diese Form:

```text
[Parameter-ID (4 Byte)] [00] [Payload-Größe (1 Byte)] [Wert]
```

Für den MONITOR-Trim sendet der Prototyp einen ein Byte langen Wert:

```text
13 93 00 00 00 01 <trim>
```

Die vom Programm erkannten Parameterereignisse sind fünf Byte lang: vier Byte ID gefolgt von einem Byte Wert. Dieses Format wurde für die vom Prototyp verwendeten Parameter beobachtet und implementiert; es ist keine allgemein von MOTU veröffentlichte Grammatik.

## Derzeit verwendete Parameter

| Parameter | ID | Kodierung / Zustand | Validierung |
|---|---|---|---|
| MONITOR-Trim | `13930000` | Ein Byte, auf 0–100 begrenzt; ein niedrigerer Trim bedeutet einen höheren Pegel | Vom Benutzer auf seiner 828 als funktionierend bestätigt |
| MONITOR Mono/Stereo | `139a0000` | Im Ereignis beobachteter Binärwert; Umschalten nur bei bekanntem Zustand erlaubt | ID vom Benutzer bestätigt; Polarität und Hardwarewirkung müssen noch geprüft werden |
| MONITOR-Mute | `139b0000` | Im Ereignis beobachteter Binärwert; Umschalten nur bei bekanntem Zustand erlaubt | ID, Polarität und Hardwarewirkung müssen noch geprüft werden |
| Trim Headphones #1 | `1388000f`, `1388000b` | Beide IDs werden mit demselben Trim-Wert 0–100 geschrieben, entsprechend den zwei `PHONES 1`-Zuordnungen in CueMix-Bridge | Aus dem Bridge abgeleitete Kandidaten; Verhältnis der IDs und Hardwareverhalten sind an der 828 des Benutzers nicht geprüft |
| Mute Headphones #1 | `0404000a` | Binärkandidat: 1 = ON, 0 = OFF; Umschalten nur bei bekanntem Zustand erlaubt | In CueMix-Bridge als `HP1 MUTE` bezeichnet; Hardwarewirkung an der 828 des Benutzers nicht geprüft |
| Mono/Stereo Headphones #1 | — | In der untersuchten CueMix-Bridge-Konfiguration wurde keine Zuordnung gefunden; die Oberfläche zeigt `N/A` und sendet keinen Befehl | Nicht verfügbar, bis eine Parameter-ID ermittelt ist |

Das Programm zeigt `dB = -trim` an. Der Benutzer hat diese Beziehung für MONITOR in CueMix 5 empirisch überprüft; sie ist keine von MOTU veröffentlichte Umrechnung. CueMix-Bridge bezeichnet beide Kopfhörer-Trim-IDs als `PHONES 1`, dokumentiert aber weder ihr Verhältnis noch, ob die dB-Umrechnung von MONITOR für Headphones #1 gilt; dessen dB-Anzeige ist vorläufig.

IDs, Encoder und Decoder sind in `src/protocol.rs` zentralisiert. Steuerungsabsichten sind separat in `src/command.rs` definiert und enthalten keine CueMix-IDs oder -Bytes.

## Grenzen und Vorsichtsmaßnahmen

- Der WebSocket und das Binärformat sind nicht offiziell dokumentiert, können sich ändern und sind nicht versions- oder modellübergreifend garantiert.
- Ein lokaler Dienst ist nicht automatisch über das Netzwerk erreichbar. Diesen WebSocket nicht direkt dem Internet oder einem nicht vertrauenswürdigen Netzwerk aussetzen.
- Erkennung, Authentifizierung, Berechtigungen, Versionsaushandlung und eine allgemeine Abfrage des Anfangszustands sind hier nicht spezifiziert.
- Mute- und MONO-Umschaltungen erfordern einen bekannten Zustand; das Programm rät ihn nicht. Der Mute-Zustand wird für MONITOR und Headphones #1 getrennt verfolgt. Die untersuchte CueMix-Bridge-Zuordnung enthält keinen Mono/Stereo-Parameter für Headphones #1; das Programm markiert ihn als nicht verfügbar, statt die MONITOR-Mono-ID wiederzuverwenden.
- Die Trim-/Mute-IDs für Headphones #1 stammen aus einem Community-Projekt, nicht aus einer offiziellen MOTU-API, und wurden noch nicht an der 828 des Benutzers getestet.
- Die offizielle Unterstützung der Netzwerksteuerung über CueMix 5 garantiert keine Unterstützung für die vom Prototyp verwendete lokale WebSocket-API.

## Community-Referenz

- [CueMix-5-Zuordnung in CueMix-Bridge](https://github.com/RadekPilich/CueMix-Bridge/blob/a8cfa1ae8bac13f0043e082a4f0f04c53dc1df3e/config/config-cuemix5.js)

## Offizielle Quellen

- [MOTU-828-Produktseite](https://motu.com/en-us/products/828/)
- [Technische Daten der MOTU 828](https://motu.com/en-us/products/828/specs/)
- [Erste Schritte und Downloads für die MOTU 828](https://motu.com/en-us/products/828/getting-started/)
