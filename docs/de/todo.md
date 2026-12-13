# TODO

## Offene Aufgaben

- [x] Das lokale Kommunikationsprotokoll mit CueMix 5 dokumentieren: [Protokollnotizen](cuemix-protocol.md).
- [x] Host, Port und Geräteseriennummer über CLI-Optionen oder Umgebungsvariablen konfigurierbar machen.
- [x] Interaktiven Tastaturmodus mit MONITOR-Pegelanzeige und großem Schritt von 3 dB über Umschalt+Pfeil hinzufügen.
- [x] Die einzeilige Anzeige durch ein kompaktes, zentriertes Ratatui-Karussell für MONITOR und HEADPHONES #1 ersetzen, mit einer vom 828-Frontdisplay inspirierten LCD-Anzeige und einer cyanfarbenen Teilkreisanzeige in dB für die Lautstärkeeinstellung (kein Audio-Meter), MUTE-Status je Ausgang (HP1-ID `0404000a` per Trace bestätigt) und MONO-Steuerung für MONITOR; HP1-Mute kann nur bei bekanntem Zustand umgeschaltet werden, und dieser Ausgang hat keine MONO-Steuerung.
- [x] Die vom Programm verwendete MONITOR-Umrechnung empirisch in CueMix prüfen: Trim 0–100 wird als 0 bis −100 dB angezeigt (vom Benutzer berichtete, inoffizielle Zuordnung).
- [x] `mute`- / `unmute`-Befehle und interaktive Taste `m` für MONITOR-Mute hinzufügen.
- [ ] Polarität, Anfangszustand und tatsächliche Wirkung der Mute-ID `139b0000` auf der 828 prüfen.
- [ ] Headphones-#1-Trim-IDs `1388000f` / `1388000b`, die Notwendigkeit beider Schreibvorgänge und `dB = -trim` an der Hardware prüfen.
- [x] Headphones-#1-Mute-ID `0404000a` im Trace bestätigen; zwei CueMix-Mute-Umschaltungen erzeugten die Zustandswerte `01` und danach `00`.
- [ ] Mute-Schreibvorgänge über `m` aus der Anwendung an der 828 testen und hörbare Wirkung sowie ON/OFF-Polarität bestätigen.
- [x] MONITOR-Mono/Stereo-Umschaltung (`toggle-mono` / Taste `o`) hinzufügen und nur bei bekanntem Anfangszustand erlauben.
- [x] MONITOR-MONO-ID `139a0000` bestätigen (Benutzerbestätigung).
- [ ] Polarität, Hardwarewirkung und Anfangszustand von MONITOR MONO `139a0000` auf der 828 prüfen (die ID selbst ist bestätigt).
- [x] Mit dem Benutzer bestätigen, dass Headphones #1 keine MONO-Steuerung hat; die Oberfläche zeigt `N/A` und sendet keinen Befehl.
- [x] Den passiven Befehl `trace` hinzufügen, der empfangene binäre WebSocket-Frames hexadezimal ausgibt.
- [x] Den optionalen Filter `trace --events` für fünf Byte lange Parameter-Event-Kandidaten hinzufügen; unbekannte IDs und der Rohmodus bleiben erhalten.
- [x] Beim zweimaligen Betätigen des Mute-Schalters von Headphones #1 `trace` verwenden; das Ereignis wurde an den passiven Client gesendet, daher war zum Ermitteln der ID kein Proxy erforderlich.

- [x] Den offiziellen Netzwerksteuerungspfad bestimmen: CueMix 5 im lokalen Netzwerk, 828 per Ethernet angeschlossen (siehe [Netzwerknotizen](network-protocol.md)).
- [ ] Benutzerhandbuch lesen und genaue Voraussetzungen an der 828 prüfen: Netzwerkerkennung, Adressierung und Sicherheit/Passwort.
- [x] `up`- / `down`-Befehle mit CueMix 5 an der 828 testen; der Benutzer bestätigte die MONITOR-Lautstärkesteuerung.
- [ ] Feststellen, ob MOTU eine unterstützte Drittanbieter-API anbietet; andernfalls Risiken des undokumentierten lokalen CueMix-5-WebSockets dokumentieren.
- [x] MONITOR-ID `13930000`, Nachrichten-/Werteformat und tatsächliche Wirkung auf die Monitorausgänge an der 828 validieren (Benutzerbestätigung).
- [x] Rust für das Steuerprogramm auswählen.
- [x] Eine erste lokale Rust-CLI mit `up`- und `down`-Befehlen erstellen (Build und Hardwaretest bestätigt).
- [ ] Spezifikationen für die physische Fernbedienung festlegen: ESP32, Potentiometer, Tasten und 3D-gedrucktes Gehäuse.
