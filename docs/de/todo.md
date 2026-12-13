# TODO

## Offene Aufgaben

- [x] Das lokale Kommunikationsprotokoll mit CueMix 5 dokumentieren: [Protokollnotizen](cuemix-protocol.md).
- [x] Host, Port und Geräteseriennummer über CLI-Optionen oder Umgebungsvariablen konfigurierbar machen.
- [x] Interaktiven Tastaturmodus mit MONITOR-Pegelanzeige und großem Schritt von 3 dB über Umschalt+Pfeil hinzufügen.
- [x] Die einzeilige Anzeige durch eine kompakte, zentrierte Ratatui-Oberfläche ersetzen: drehbarer MONITOR-Lautstärkeregler, gut sichtbare dB-Anzeige und MUTE-/MONO-Zustand.
- [x] Die vom Programm verwendete MONITOR-Umrechnung empirisch in CueMix prüfen: Trim 0–100 wird als 0 bis −100 dB angezeigt (vom Benutzer berichtete, inoffizielle Zuordnung).
- [x] `mute`- / `unmute`-Befehle und interaktive Taste `m` für MONITOR-Mute hinzufügen.
- [ ] Polarität, Anfangszustand und tatsächliche Wirkung der Mute-ID `139b0000` auf der 828 prüfen.
- [x] MONITOR-Mono/Stereo-Umschaltung (`toggle-mono` / Taste `o`) hinzufügen und nur bei bekanntem Anfangszustand erlauben.
- [x] MONITOR-MONO-ID `139a0000` bestätigen (Benutzerbestätigung).
- [ ] Polarität, Hardwarewirkung und Anfangszustand von MONITOR MONO `139a0000` auf der 828 prüfen (die ID selbst ist bestätigt).

- [x] Den offiziellen Netzwerksteuerungspfad bestimmen: CueMix 5 im lokalen Netzwerk, 828 per Ethernet angeschlossen (siehe [Netzwerknotizen](network-protocol.md)).
- [ ] Benutzerhandbuch lesen und genaue Voraussetzungen an der 828 prüfen: Netzwerkerkennung, Adressierung und Sicherheit/Passwort.
- [x] `up`- / `down`-Befehle mit CueMix 5 an der 828 testen; der Benutzer bestätigte die MONITOR-Lautstärkesteuerung.
- [ ] Feststellen, ob MOTU eine unterstützte Drittanbieter-API anbietet; andernfalls Risiken des undokumentierten lokalen CueMix-5-WebSockets dokumentieren.
- [x] MONITOR-ID `13930000`, Nachrichten-/Werteformat und tatsächliche Wirkung auf die Monitorausgänge an der 828 validieren (Benutzerbestätigung).
- [x] Rust für das Steuerprogramm auswählen.
- [x] Eine erste lokale Rust-CLI mit `up`- und `down`-Befehlen erstellen (Build und Hardwaretest bestätigt).
- [ ] Spezifikationen für die physische Fernbedienung festlegen: ESP32, Potentiometer, Tasten und 3D-gedrucktes Gehäuse.
