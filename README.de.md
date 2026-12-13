# 828-remote — Netzwerk-Fernbedienung für MOTU 828

**Sprachen:** [English](README.md) · [Français](README.fr.md) · [Español](README.es.md) · Deutsch

<p align="center">
  <img src="https://cdn-data.motu.com/django_prod/filer_public/47/c7/47c7aa30-d21f-4d4f-954f-8c663ecf3644/828-hero-on-black-bkgnd2.jpg" width="800" alt="MOTU-828-Audiointerface">
</p>
<p align="center"><sub>Offizielles Produktbild: <a href="https://motu.com/en-us/products/828/">MOTU-828-Produktseite</a></sub></p>

## Überblick

Dieses Projekt soll eine Fernbedienung für die aktuelle MOTU 828 (Modell 2024, nicht das ältere Modell) entwickeln. Langfristig soll das Audiointerface über ein Netzwerk gesteuert werden können.

## Danksagung

Ein großes Dankeschön an das Community-Projekt [CueMix-Bridge](https://github.com/RadekPilich/CueMix-Bridge). Dessen Quellcode lieferte wertvolle Informationen über das CueMix-Protokoll und das Nachrichtenformat. CueMix-Bridge ist ein inoffizielles Projekt; MOTU dokumentiert oder garantiert dieses Protokoll nicht. Technische Einzelheiten und Einschränkungen stehen in den [CueMix-5-Protokollnotizen](docs/de/cuemix-protocol.md).

## Erster Schritt: lokaler Rust-Prototyp

Das Programm **828-remote** verbindet sich mit dem WebSocket von CueMix 5. Das Cargo-Paket heißt `remote-828`, da Rust keine Paketnamen erlaubt, die mit einer Ziffer beginnen. Ohne angegebenen Befehl öffnet es eine kompakte, zentrierte Ratatui-MONITOR-Oberfläche mit drehbarem Lautstärkeregler, gut sichtbarer dB-Anzeige und Mute-/Mono-Status (ON/OFF oder `?`, wenn unbekannt). ↑/↓ ändert den Pegel um 1 dB; sobald das Terminal eine Tastenwiederholung meldet, wird beim Halten alle 250 ms wiederholt und nach 1/3/5 Sekunden auf 2/3/5 dB beschleunigt. Umschalt+↑/↓ ändert den Pegel um 3 dB. Mit `m` wird MONITOR-Mute umgeschaltet, mit `o` MONITOR zwischen Mono und Stereo, und mit `q` oder Esc wird das Programm beendet.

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

Die Verbindung kann auch über Umgebungsvariablen konfiguriert werden:

```sh
export MOTU_HOST=127.0.0.1
export MOTU_PORT=1281
export MOTU_SERIAL=828E0000XX
mise run control -- up
```

Die fiktive Seriennummer durch die eigene ersetzen. `MOTU_HOST`, `MOTU_PORT` und `MOTU_SERIAL` werden verwendet, sofern sie nicht durch die jeweilige CLI-Option überschrieben werden. Alternativ überschreibt `MOTU_WS_URL='ws://127.0.0.1:1281/828E0000XX'` die vollständige URL (einschließlich der CLI-Verbindungsoptionen). Hilfe gibt es mit `mise run control -- --help`.

Die MONITOR-Steuerung und die Befehle `up` / `down` wurden vom Benutzer auf seiner 828 als funktionsfähig bestätigt. Andere CueMix-Parameter wurden noch nicht überprüft. Weitere Informationen enthalten die [CueMix-5-Protokollnotizen](docs/de/cuemix-protocol.md).

## Langfristiges Ziel

Eine physische Fernbedienung mit Komponenten wie diesen bauen:

- ESP32;
- Potentiometer und Tasten;
- ein für den 3D-Druck ausgelegtes Gehäuse (PLA oder ein anderes Material).

## Dokumentation

- [Architektur und Zuständigkeiten der Komponenten](docs/de/architecture.md)
- [Kommunikationsprotokoll mit CueMix 5](docs/de/cuemix-protocol.md)
- [Hinweise zum Netzwerkprotokoll](docs/de/network-protocol.md)
- [Projektaufgabenliste](docs/de/todo.md)

Spezifikationen und Projektentscheidungen werden im weiteren Verlauf in Markdown-Dateien dokumentiert.
