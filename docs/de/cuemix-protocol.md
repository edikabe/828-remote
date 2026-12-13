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
| Mute Headphones #1 | `0404000a` | Binärzustand 0/1; diese ID gefolgt von `00 01` und 0/1 wird nur bei bekanntem Zustand geschrieben; CueMix-Bridge nennt sie `HP1 MUTE` (`type: 1`) | Trace des Benutzers erfasste bei zwei CueMix-Mute-Umschaltungen `01` und danach `00`; Wirkung der Schreibvorgänge aus der Anwendung muss noch getestet werden |
| Trim Headphones #2 | `1388000d`, `13880009` | Die Anwendung schreibt beide Kandidaten-IDs mit demselben Trim-Wert 0–100, entsprechend den zwei `PHONES 2`-Zuordnungen in CueMix-Bridge | Community-Kandidaten; welche IDs Events senden und ob beide Schreibvorgänge nötig sind, muss an der 828 geprüft werden |
| Mute Headphones #2 | `0404000c` | Binärzustand 0/1; diese ID gefolgt von `00 01` und 0/1 wird nur bei bekanntem Zustand geschrieben | Trace des Benutzers erfasste bei HP2-Mute `01` und danach `00`; Schreibvorgänge aus der Anwendung müssen getestet werden |
| Mono/Stereo Headphones #2 | — | In der untersuchten CueMix-5-Konfiguration von CueMix-Bridge keine Zuordnung gefunden; die Oberfläche zeigt `N/A` und sendet keinen Befehl | Das Fehlen einer Hardware-Steuerung ist nicht bestätigt |
| Fader `PHONES MIXES` | `03f801cc`, `03f80224` | CueMix-Bridge bezeichnet beide als `16A-IN HEADPHONES`; es sind 8-Byte-Hi-Res-Faderparameter, keine Mute-Tasten | Diese Einträge liefern keine alternative Mute-ID |
| Mono/Stereo Headphones #1 | — | Der Benutzer bestätigt, dass dieser Ausgang keine Mono-Steuerung hat; die Oberfläche zeigt `N/A` und sendet keinen Befehl | Vom Benutzer bestätigt; CueMix-Bridge enthält ebenfalls keine HP1-Mono-Zuordnung |

## Unbekannte Parameterereignisse erfassen

Führe `mise run control -- trace` bei geöffnetem CueMix 5 aus, um passiv alle empfangenen Binärframes hexadezimal auszugeben; es werden keine CueMix-Parameter geschrieben. Für eine gefilterte Ansicht verwende `mise run control -- trace --events`: Jeder fünf Byte lange Frame wird als möglicher Parameter-Event (`4-Byte-ID + 1-Byte-Wert`) angezeigt, bekannte IDs werden benannt und unbekannte IDs bleiben sichtbar. Frames anderer Längen werden ausgeblendet; dies ist eine Heuristik auf Grundlage des beobachteten Datenverkehrs, keine offizielle MOTU-Spezifikation. Mit `trace --raw` (oder einfachem `trace`) lassen sich alle Frames anzeigen. Beispielsweise lösten zwei Klicks auf Mute für Headphones #1 auf der 828 des Benutzers `04 04 00 0a 01` und `04 04 00 0a 00` aus. Trace ist kein transparenter Proxy und sieht keinen Verkehr, den CueMix nicht an verbundene Clients sendet; fehlt ein gesuchter Event, kann ein Proxy oder Mitschnitt im tatsächlichen CueMix-zu-Dienst-Pfad nötig sein.

Das Programm zeigt `dB = -trim` an. Der Benutzer hat diese Beziehung für MONITOR in CueMix 5 empirisch überprüft; sie ist keine von MOTU veröffentlichte Umrechnung. CueMix-Bridge ordnet jeweils zwei Trim-IDs `PHONES 1` und `PHONES 2` zu, dokumentiert aber weder deren Verhältnis noch, ob die MONITOR-dB-Umrechnung für die Kopfhörerausgänge gilt; beide dB-Anzeigen sind vorläufig und werden in der Oberfläche mit vorangestelltem `~` markiert.

IDs, Encoder und Decoder sind in `src/protocol.rs` zentralisiert. Steuerungsabsichten sind separat in `src/command.rs` definiert und enthalten keine CueMix-IDs oder -Bytes.

## Grenzen und Vorsichtsmaßnahmen

- Der WebSocket und das Binärformat sind nicht offiziell dokumentiert, können sich ändern und sind nicht versions- oder modellübergreifend garantiert.
- Ein lokaler Dienst ist nicht automatisch über das Netzwerk erreichbar. Diesen WebSocket nicht direkt dem Internet oder einem nicht vertrauenswürdigen Netzwerk aussetzen.
- Erkennung, Authentifizierung, Berechtigungen, Versionsaushandlung und eine allgemeine Abfrage des Anfangszustands sind hier nicht spezifiziert.
- Mute- und MONO-Umschaltungen erfordern einen bekannten Zustand; das Programm rät ihn nicht. Der Trace des Benutzers erfasste die Headphones-#1-Mute-ID `0404000a`; die Anwendung kann diesen Zustand nun verfolgen und unter dieser ID schreiben, der Schreibvorgang aus der Anwendung muss aber noch an der 828 getestet werden.
- Im Abschnitt `PHONES MIXES` listet CueMix-Bridge `03f801cc` und `03f80224` als `16A-IN HEADPHONES`-Fader, nicht als Mute-Steuerungen. In der untersuchten CueMix-5-Zuordnung wurde keine andere HP1-Mute-ID gefunden.
- Der Benutzer bestätigt, dass Headphones #1 keine Mono-Steuerung besitzt; das Programm markiert sie als nicht verfügbar, statt die MONITOR-Mono-ID wiederzuverwenden. In der untersuchten CueMix-Bridge-Konfiguration wurde keine HP2-Mono-Zuordnung gefunden; das beweist nicht, dass die Steuerung auf dem Gerät fehlt.
- HP1-Trim-IDs `1388000f`/`1388000b` und HP2-Trim-IDs `1388000d`/`13880009` bleiben Community-Kandidaten, keine offizielle MOTU-API. Kopfhörer-Trims, Schreiben beider IDs und die dB-Zuordnung müssen an der 828 noch geprüft werden.
- HP1-Mute-ID `0404000a` und HP2-Mute-ID `0404000c` wurden im Trace erfasst; Mute-Schreibvorgänge aus der Anwendung wurden an der Hardware noch nicht getestet.
- Die offizielle Unterstützung der Netzwerksteuerung über CueMix 5 garantiert keine Unterstützung für die vom Prototyp verwendete lokale WebSocket-API.

## Community-Referenz

- [CueMix-5-Zuordnung in CueMix-Bridge](https://github.com/RadekPilich/CueMix-Bridge/blob/a8cfa1ae8bac13f0043e082a4f0f04c53dc1df3e/config/config-cuemix5.js)

## Offizielle Quellen

- [MOTU-828-Produktseite](https://motu.com/en-us/products/828/)
- [Technische Daten der MOTU 828](https://motu.com/en-us/products/828/specs/)
- [Erste Schritte und Downloads für die MOTU 828](https://motu.com/en-us/products/828/getting-started/)
