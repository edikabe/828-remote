# 828-remote — Netzwerk-Fernbedienung für MOTU 828

**Sprachen:** [English](README.md) · [Français](README.fr.md) · [Español](README.es.md) · Deutsch

## Überblick

Dieses Projekt soll eine Fernbedienung für die aktuelle MOTU 828 (Modell 2024, nicht das ältere Modell) entwickeln. Langfristig soll das Audiointerface über ein Netzwerk gesteuert werden können.

## Danksagung

Ein großes Dankeschön an das Community-Projekt [CueMix-Bridge](https://github.com/RadekPilich/CueMix-Bridge). Dessen Quellcode lieferte wertvolle Informationen über das CueMix-Protokoll und das Nachrichtenformat. CueMix-Bridge ist ein inoffizielles Projekt; MOTU dokumentiert oder garantiert dieses Protokoll nicht. Technische Einzelheiten und Einschränkungen stehen in den [CueMix-5-Protokollnotizen](docs/protocole-cuemix.md).

## Erster Schritt: lokaler Rust-Prototyp

Das Programm **828-remote** verbindet sich mit dem WebSocket von CueMix 5. Das Cargo-Paket heißt `remote-828`, da Rust keine Paketnamen erlaubt, die mit einer Ziffer beginnen. Ohne angegebenen Befehl startet das Programm im interaktiven Modus: ↑ erhöht den MONITOR-Pegel um 1 dB, ↓ verringert ihn, und Umschalt+↑/↓ ändert den Pegel um 3 dB. Mit `m` wird MONITOR-Mute umgeschaltet, mit `o` MONITOR zwischen Mono und Stereo, und mit `q` oder Esc wird das Programm beendet. Die Anzeige zeigt den Pegel in dB, den CueMix-Rohwert (Trim 0–100) und den Mute-/Mono-Status (ON/OFF oder `?`, wenn unbekannt).

Der Benutzer hat die Zuordnung `dB = -trim` auf seiner 828 empirisch bestätigt. Sie ist eine Beobachtung und keine offizielle MOTU-Protokollspezifikation.

```sh
mise install
mise run build
mise run control --
mise run control -- interactive
```

Die interaktive Taste `m` schaltet MONITOR-Mute nur um, wenn CueMix den aktuellen Zustand übermittelt hat. Die Einzelbefehle `mute` und `unmute` erzwingen Mute ein- beziehungsweise ausgeschaltet. `toggle-mono` schaltet MONITOR nur dann zwischen Mono und Stereo um, wenn der aktuelle Zustand bekannt ist. Der Benutzer hat bestätigt, dass die MONITOR-MONO-ID `139a0000` korrekt ist; ihre Hardwarewirkung, Polarität und das Verhalten des Anfangszustands müssen auf der 828 noch überprüft werden. Die Mute-ID `139b0000` und ihr Verhalten sind ebenfalls noch nicht verifiziert. Die Einzelbefehle `up` und `down` sind ebenfalls verfügbar.

Die Beispiel-Seriennummer `828E0000XX` ist fiktiv; ersetze sie mit `--serial` oder `MOTU_SERIAL` durch deine eigene. Standardmäßig verwendet die Anwendung `127.0.0.1:1281`:

```sh
mise run control -- --host 192.168.1.20 --port 1281 --serial 828E0000XX interactive
mise run control -- --host 127.0.0.1 --port 1281 --serial 828E0000XX up
mise run control -- mute
mise run control -- unmute
mise run control -- toggle-mono
```

Die Verbindungsoptionen `--host`, `--port` und `--serial` können auch über `MOTU_HOST`, `MOTU_PORT` und `MOTU_SERIAL` gesetzt werden. `MOTU_WS_URL` überschreibt die vollständige URL. Hilfe gibt es mit `mise run control -- --help`.

Die MONITOR-Steuerung und die Befehle `up` / `down` wurden vom Benutzer auf seiner 828 als funktionsfähig bestätigt. Andere CueMix-Parameter wurden noch nicht überprüft. Weitere Informationen enthalten die [CueMix-5-Protokollnotizen](docs/protocole-cuemix.md).

## Langfristiges Ziel

Eine physische Fernbedienung mit Komponenten wie diesen bauen:

- ESP32;
- Potentiometer und Tasten;
- ein für den 3D-Druck ausgelegtes Gehäuse (PLA oder ein anderes Material).

## Dokumentation

- [Architektur und Zuständigkeiten der Komponenten](docs/architecture.md)
- [Kommunikationsprotokoll mit CueMix 5](docs/protocole-cuemix.md)
- [Hinweise zum Netzwerkprotokoll](docs/protocole-reseau.md)

Spezifikationen und Projektentscheidungen werden im weiteren Verlauf in Markdown-Dateien dokumentiert.
