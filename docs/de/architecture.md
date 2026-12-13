# Architektur und Zuständigkeiten

## Leitprinzip

Die Zuständigkeiten sollen getrennt bleiben: Die physische Fernbedienung kennt keine proprietären CueMix-Details, und Benutzeroberflächen erstellen keine MOTU-Protokollpakete direkt. Die bisher beobachteten CueMix-Nachrichten sind nicht offiziell dokumentiert und müssen isoliert sowie austauschbar bleiben.

## Aktueller Stand

Der Prototyp `828-remote` ist ein Rust-Programm, das auf dem Computer läuft, auf dem CueMix 5 ausgeführt wird. Es verbindet sich mit CueMix' lokalem WebSocket und bietet ein Karussell für MONITOR und HEADPHONES #1. Lautstärke und Mute-Zustand gelten jeweils für den ausgewählten Ausgang. Die Trim-/Mute-IDs für Headphones #1 stammen aus einem Community-Projekt und müssen an der Hardware geprüft werden; für Headphones #1 ist keine Mono-Parameter-ID bekannt, daher wird diese Steuerung als nicht verfügbar angezeigt.

Der Code ist nach Zuständigkeiten aufgeteilt: `src/command.rs` definiert das Enum `ControlCommand`, den Steuerzustand und das synchrone Trait `Command`, das eine Absicht anwendet und gegebenenfalls eine abstrakte Aktion erzeugt. Der CLI-Parser und der Tastaturdecoder übersetzen ihre Auslöser in dasselbe Enum; keiner von beiden erstellt Protokollframes. `src/protocol.rs` zentralisiert benannte CueMix-Parameter-IDs, die Aktionskodierung und die Ereignisdekodierung. `src/main.rs` koordiniert Auslöser, WebSocket-Transport und Tastaturereignisse; `src/ui.rs` zeichnet das kompakte, zentrierte Ratatui-Ausgangskarussell. Eine zukünftige Netzwerkquelle kann daher dieselbe Befehlsschicht verwenden, ohne von Tastatureingaben oder dem Binärprotokoll abhängig zu sein.

Der Benutzer hat die MONITOR-MONO-ID `139a0000` bestätigt. Hardwarewirkung, Polarität und übermittelter Anfangszustand müssen noch geprüft werden; auch die Mute-ID `139b0000` ist nicht validiert.

## Geplante Komponenten

### 1. Befehlsschnittstellen

- **Lokale CLI (vorhanden):** Verbindungseinstellungen, Einzelbefehle (`up`, `down`, `mute`, `unmute`) und ein kompaktes, zentriertes Ratatui-Karussell mit einer vom Frontdisplay der 828 inspirierten LCD-Anzeige. Die cyanfarbene Teilkreisanzeige in dB ist vom Ausgangsdial des 828-Frontdisplays inspiriert und stellt die Lautstärkeeinstellung dar, keine Audio-Meterdaten. MUTE-/MONO-Status gelten jeweils für MONITOR oder HEADPHONES #1. Zeigt Zustand und Fehler an.
- **Netzwerk-API (zukünftig):** Nimmt Befehle von der ESP32-Fernbedienung entgegen und gibt relevante Zustände zurück. Sie bietet stabile Fachoperationen statt CueMix-IDs oder Protokollbytes.
- Schnittstellen rufen die Steuerschicht auf; sie kommunizieren nicht direkt mit dem CueMix-WebSocket.

### 2. Fachliche Steuerung

Definiert transportunabhängige Operationen, zum Beispiel: Ausgang auswählen, dessen Pegel und Mute steuern, MONITOR zwischen Mono und Stereo umschalten und den Zustand jedes Ausgangs abfragen. Diese Schicht verantwortet Grenzen, Semantik und Einheitenumrechnungen.

Die Beziehung `dB = -trim` wurde empirisch nur für MONITOR bestätigt; für Headphones #1 ist sie bis zur Hardwareprüfung vorläufig. Sie ist keine offizielle MOTU-Regel. Unbekannter Zustand muss unbekannt bleiben: Für ein Umschalten von Mute oder MONO darf kein Zustand angenommen werden.

### 3. CueMix-5-Adapter (vorhanden, zu isolieren)

Nur diese Komponente darf den CueMix-WebSocket, binäre IDs, das Paketformat und deren Interpretation kennen. Sie übersetzt Fachoperationen in CueMix-Nachrichten, hält die Verbindung und meldet Ereignisse/Zustände. Sie muss mit ausbleibenden Antworten, Verbindungsabbrüchen und unbekannten Werten umgehen.

Nicht offiziell dokumentierte IDs und Frames bleiben in diesem Adapter und sind in `cuemix-protocol.md` beschrieben. Auf Hardware nicht validierte Steuerungen müssen als solche gekennzeichnet sein.

### 4. Gateway-Dienst (zukünftig)

Läuft auf dem Computer, der mit CueMix 5 verbunden ist. Er verbindet die Netzwerk-API mit der Steuerschicht und damit mit dem CueMix-Adapter. Er darf kein zweiter Ort werden, an dem das MOTU-Protokoll neu implementiert wird. Netzwerkzugriff, mögliche Authentifizierung und Transportwahl (HTTP, WebSocket oder anderes) müssen vor der Implementierung festgelegt werden.

Das aktuelle Programm ist noch kein Netzwerk-Proxy: Es steuert CueMix lokal und leitet keine Anfragen eines anderen Geräts weiter.

### 5. ESP32-Fernbedienung (zukünftig)

Liest Potentiometer und Tasten, führt erforderliche Hardwareverarbeitung durch (zum Beispiel Filterung und Entprellung) und sendet anschließend Fachbefehle über die Netzwerk-API. Sie enthält weder CueMix-IDs noch proprietäre Paketlogik oder Entscheidungen zur Umrechnung von CueMix-Parametern.

## Diagramm

```mermaid
flowchart LR
    CLI["Lokale CLI<br/>(vorhanden)"] <--> CTRL["Fachliche Steuerung<br/>(herauszulösen)"]
    CTRL <--> ADAPTER["CueMix-5-Zugriff<br/>(zu isolieren)"]
    ADAPTER <--> CQM["CueMix 5"]
    CQM <--> MOTU["MOTU 828"]

    ESP["ESP32-Fernbedienung<br/>(zukünftig)"] <-.-> API["Netzwerk-API<br/>(zukünftig)"]
    API <-.-> GW["Gateway-Dienst<br/>(zukünftig)"]
    GW <-.-> CTRL
```

Durchgezogene Linien zeigen den aktuellen lokalen Pfad; gestrichelte Linien stehen für noch zu entwickelnde Netzwerkkomponenten. Bidirektionale Pfeile stehen für Befehle an das Interface und zurückgemeldete Zustände für die Benutzeroberflächen.

Die lokale CLI verwendet die fachliche Steuerung und den Adapter direkt, ohne die Netzwerk-API zu durchlaufen.

## Regeln für die Weiterentwicklung

- Den ESP32 nicht an das proprietäre CueMix-Protokoll koppeln.
- Fachlogik nicht von Tastaturtasten, Netzwerktransport oder CueMix-Bytes abhängig machen.
- CueMix-IDs, Encoder und Decoder im Adapter zentralisieren.
- Den von CueMix bestätigten Zustand vom lediglich angeforderten Zustand einer Oberfläche trennen.
- Umrechnungen, Grenzen, unbekannte Zustände und Kodierungen ohne Hardware testen; Hardwarevalidierung separat dokumentieren.
- Netzwerkprotokoll, Authentifizierung und Gateway-Betrieb erst bei der Spezifikation dieser Komponente festlegen.
