use std::{env, io::IsTerminal};

use crate::{
    Mode,
    command::{ControlCommand, Direction},
    locale::Locale,
};

pub fn print(text: &str) {
    let color =
        std::io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none_or(|v| v.is_empty());
    for line in text.lines() {
        if color
            && !line.starts_with(' ')
            && (line.ends_with(':')
                || line.starts_with("Usage:")
                || line.starts_with("Utilisation :")
                || line.starts_with("Uso:")
                || line.starts_with("Verwendung:"))
        {
            println!("\x1b[1;36m{line}\x1b[0m");
        } else if color && line.starts_with("  ") {
            let rest = &line[2..];
            let end = rest.find(' ').unwrap_or(rest.len());
            let word = &rest[..end];
            if [
                "interactive",
                "trace",
                "up",
                "down",
                "mute",
                "unmute",
                "toggle-mute",
                "mono-on",
                "mono-off",
                "toggle-mono",
                "serve",
            ]
            .contains(&word)
            {
                println!("  \x1b[1;36m{word}\x1b[0m{}", &rest[end..]);
            } else {
                println!("{line}");
            }
        } else {
            println!("{line}");
        }
    }
}

pub fn connection(locale: Locale) -> String {
    let (heading, host, port, serial, url, precedence, default) = match locale {
        Locale::En => (
            "Connection options",
            "CueMix host",
            "CueMix port",
            "Device serial number",
            "Full WebSocket URL; overrides the options above",
            "Flags override their corresponding environment variables.",
            "default",
        ),
        Locale::Fr => (
            "Options de connexion",
            "Hôte CueMix",
            "Port CueMix",
            "Numéro de série de l’appareil",
            "URL WebSocket complète ; prioritaire sur les options ci-dessus",
            "Les options sont prioritaires sur leurs variables d’environnement.",
            "défaut",
        ),
        Locale::Es => (
            "Opciones de conexión",
            "Host de CueMix",
            "Puerto de CueMix",
            "Número de serie del dispositivo",
            "URL WebSocket completa; prevalece sobre las opciones anteriores",
            "Las opciones prevalecen sobre sus variables de entorno.",
            "predeterminado",
        ),
        Locale::De => (
            "Verbindungsoptionen",
            "CueMix-Host",
            "CueMix-Port",
            "Seriennummer des Geräts",
            "Vollständige WebSocket-URL; hat Vorrang vor den Optionen oben",
            "Optionen haben Vorrang vor ihren Umgebungsvariablen.",
            "Vorgabe",
        ),
    };
    format!(
        "{heading}:\n  --host HOST      MOTU_HOST    {host} ({default}: {})\n  --port PORT      MOTU_PORT    {port} ({default}: {})\n  --serial SERIAL  MOTU_SERIAL  {serial} ({default}: {})\n                   MOTU_WS_URL  {url}\n  {precedence}",
        crate::DEFAULT_HOST,
        crate::DEFAULT_PORT,
        crate::DEFAULT_SERIAL
    )
}

pub fn command_list(locale: Locale) -> String {
    let descriptions = match locale {
        Locale::En => [
            "Open the interactive interface (default)",
            "Show WebSocket frames or events",
            "Raise MONITORS volume by 1 dB",
            "Lower MONITORS volume by 1 dB",
            "Mute MONITORS",
            "Unmute MONITORS",
            "Toggle output mute",
            "Enable MONITORS mono",
            "Disable MONITORS mono",
            "Toggle MONITORS mono",
            "Start the local REST and WebSocket API",
        ],
        Locale::Fr => [
            "Ouvrir l’interface interactive (par défaut)",
            "Afficher les trames ou événements WebSocket",
            "Augmenter MONITORS de 1 dB",
            "Baisser MONITORS de 1 dB",
            "Couper le son de MONITORS",
            "Rétablir le son de MONITORS",
            "Activer ou désactiver le muet de la sortie",
            "Activer le mono de MONITORS",
            "Désactiver le mono de MONITORS",
            "Activer ou désactiver le mono de MONITORS",
            "Démarrer l’API REST et WebSocket locale",
        ],
        Locale::Es => [
            "Abrir la interfaz interactiva (predeterminado)",
            "Mostrar tramas o eventos WebSocket",
            "Subir MONITORS 1 dB",
            "Bajar MONITORS 1 dB",
            "Silenciar MONITORS",
            "Activar sonido de MONITORS",
            "Alternar silencio de la salida",
            "Activar mono de MONITORS",
            "Desactivar mono de MONITORS",
            "Alternar mono de MONITORS",
            "Iniciar la API REST y WebSocket local",
        ],
        Locale::De => [
            "Interaktive Oberfläche öffnen (Vorgabe)",
            "WebSocket-Frames oder Ereignisse anzeigen",
            "MONITORS um 1 dB erhöhen",
            "MONITORS um 1 dB senken",
            "MONITORS stummschalten",
            "MONITORS-Stummschaltung aufheben",
            "Ausgang stummschalten oder aktivieren",
            "MONITORS-Mono einschalten",
            "MONITORS-Mono ausschalten",
            "MONITORS-Mono umschalten",
            "Lokale REST- und WebSocket-API starten",
        ],
    };
    [
        "interactive",
        "trace",
        "up",
        "down",
        "mute",
        "unmute",
        "toggle-mute",
        "mono-on",
        "mono-off",
        "toggle-mono",
        "serve",
    ]
    .iter()
    .zip(descriptions)
    .enumerate()
    .map(|(i, (name, description))| {
        let output = match locale {
            Locale::En => "output",
            Locale::Fr => "la sortie",
            Locale::Es => "la salida",
            Locale::De => "Ausgang",
        };
        let description = if (2..=5).contains(&i) {
            description.replace("MONITORS", output)
        } else {
            description.replace("MONITORS", "MONITORING")
        };
        format!("  {name:<12} {description}")
    })
    .collect::<Vec<_>>()
    .join("\n")
}

pub fn command(mode: Mode, locale: Locale) -> String {
    let (name, options, descriptions) = match mode {
        Mode::Interactive => (
            "interactive",
            "",
            [
                "Open the interactive output controls.",
                "Ouvrir les commandes interactives des sorties.",
                "Abrir los controles interactivos de salida.",
                "Interaktive Ausgangssteuerung öffnen.",
            ],
        ),
        Mode::Trace(_) => (
            "trace",
            " [--raw | --events]",
            [
                "Print raw WebSocket frames or five-byte event candidates, including unknown IDs.",
                "Afficher les trames WebSocket brutes ou les événements candidats de cinq octets, même inconnus.",
                "Mostrar tramas WebSocket o posibles eventos de cinco bytes, incluidos IDs desconocidos.",
                "WebSocket-Frames oder mögliche Fünf-Byte-Ereignisse mit unbekannten IDs anzeigen.",
            ],
        ),
        Mode::Rest => (
            "serve",
            " [--no-logs | --log-level LEVEL]",
            [
                "Start the local REST and WebSocket API on 127.0.0.1:8280.",
                "Démarrer l’API REST et WebSocket locale sur 127.0.0.1:8280.",
                "Iniciar la API REST y WebSocket local en 127.0.0.1:8280.",
                "Lokale REST- und WebSocket-API auf 127.0.0.1:8280 starten.",
            ],
        ),
        Mode::Command(ControlCommand::AdjustVolume {
            direction: Direction::Louder,
            ..
        }) => (
            "up",
            "",
            [
                "Raise MONITORS volume by 1 dB if known.",
                "Augmenter le volume MONITORS de 1 dB si son niveau est connu.",
                "Subir el volumen de MONITORS 1 dB si se conoce el nivel.",
                "MONITORS-Lautstärke bei bekanntem Pegel um 1 dB erhöhen.",
            ],
        ),
        Mode::Command(ControlCommand::AdjustVolume {
            direction: Direction::Quieter,
            ..
        }) => (
            "down",
            "",
            [
                "Lower MONITORS volume by 1 dB if known.",
                "Baisser le volume MONITORS de 1 dB si son niveau est connu.",
                "Bajar el volumen de MONITORS 1 dB si se conoce el nivel.",
                "MONITORS-Lautstärke bei bekanntem Pegel um 1 dB senken.",
            ],
        ),
        Mode::Command(ControlCommand::SetMute { muted: true, .. }) => (
            "mute",
            "",
            [
                "Mute MONITORS, even if its mute state is unknown.",
                "Couper le son de MONITORS, même si son état est inconnu.",
                "Silenciar MONITORS, incluso si se desconoce su estado.",
                "MONITORS auch bei unbekanntem Status stummschalten.",
            ],
        ),
        Mode::Command(ControlCommand::SetMute { muted: false, .. }) => (
            "unmute",
            "",
            [
                "Unmute MONITORS, even if its mute state is unknown.",
                "Rétablir le son de MONITORS, même si son état est inconnu.",
                "Activar el sonido de MONITORS, incluso si se desconoce su estado.",
                "MONITORS auch bei unbekanntem Status einschalten.",
            ],
        ),
        Mode::Command(ControlCommand::ToggleMute(_)) => (
            "toggle-mute",
            "",
            [
                "Toggle MONITORS mute when its state is known.",
                "Activer ou désactiver le muet de MONITORS si son état est connu.",
                "Alternar el silencio de MONITORS si se conoce su estado.",
                "MONITORS bei bekanntem Status stummschalten oder aktivieren.",
            ],
        ),
        Mode::Command(ControlCommand::SetMono { mono: true, .. }) => (
            "mono-on",
            "",
            [
                "Enable MONITORS mono.",
                "Activer le mono de MONITORS.",
                "Activar mono de MONITORS.",
                "MONITORS-Mono einschalten.",
            ],
        ),
        Mode::Command(ControlCommand::SetMono { mono: false, .. }) => (
            "mono-off",
            "",
            [
                "Disable MONITORS mono.",
                "Désactiver le mono de MONITORS.",
                "Desactivar mono de MONITORS.",
                "MONITORS-Mono ausschalten.",
            ],
        ),
        Mode::Command(ControlCommand::ToggleMono(_)) => (
            "toggle-mono",
            "",
            [
                "Toggle MONITORS mono if its state is known.",
                "Activer ou désactiver le mono de MONITORS si son état est connu.",
                "Alternar mono de MONITORS si se conoce su estado.",
                "MONITORS-Mono bei bekanntem Status umschalten.",
            ],
        ),
        Mode::Command(_) => unreachable!("not a CLI command"),
    };
    let (index, usage) = match locale {
        Locale::En => (0, "Usage"),
        Locale::Fr => (1, "Utilisation"),
        Locale::Es => (2, "Uso"),
        Locale::De => (3, "Verwendung"),
    };
    let targetable = matches!(
        mode,
        Mode::Command(
            ControlCommand::AdjustVolume { .. }
                | ControlCommand::SetMute { .. }
                | ControlCommand::ToggleMute(_)
        )
    );
    let (selected, output_help) = match locale {
        Locale::En => (
            "selected output",
            "--output OUTPUT (default: monitors12)\n  Outputs: monitors12, headphones1, headphones2, line12, line34, line56, line78, line910\n  Mute is available only for monitors12, headphones1, headphones2 and line34.\n  Line volume changes require both channel levels to be known and equal.",
        ),
        Locale::Fr => (
            "la sortie sélectionnée",
            "--output SORTIE (défaut : monitors12)\n  Sorties : monitors12, headphones1, headphones2, line12, line34, line56, line78, line910\n  Muet disponible uniquement pour monitors12, headphones1, headphones2 et line34.\n  Le volume LINE OUT exige deux niveaux connus et identiques.",
        ),
        Locale::Es => (
            "la salida seleccionada",
            "--output SALIDA (predeterminado: monitors12)\n  Salidas: monitors12, headphones1, headphones2, line12, line34, line56, line78, line910\n  Silencio disponible solo para monitors12, headphones1, headphones2 y line34.\n  El volumen LINE OUT requiere dos niveles conocidos e iguales.",
        ),
        Locale::De => (
            "den gewählten Ausgang",
            "--output AUSGANG (Vorgabe: monitors12)\n  Ausgänge: monitors12, headphones1, headphones2, line12, line34, line56, line78, line910\n  Stummschaltung nur für monitors12, headphones1, headphones2 und line34.\n  LINE-OUT-Lautstärke erfordert zwei bekannte, gleiche Pegel.",
        ),
    };
    let description = if targetable {
        descriptions[index].replace("MONITORS", selected)
    } else {
        descriptions[index].replace("MONITORS", "MONITORING")
    };
    let details = match mode {
        Mode::Trace(_) => {
            "\n  --raw       WebSocket frames (default)\n  --events    Parameter events (5 bytes)"
        }
        Mode::Rest => {
            "\n  --no-logs\n  --log-level LEVEL  (off | error | warn | info | debug | trace)\n\n  GET /ws\n  POST/PUT /volume/{OUTPUT}\n  OUTPUT: monitors12, headphones1, headphones2,\n          line12, line34, line56, line78, line910"
        }
        _ => "",
    };
    let output_option = if targetable { " [--output OUTPUT]" } else { "" };
    let output_details = if targetable {
        format!("\n\n  {output_help}")
    } else {
        String::new()
    };
    format!(
        "{usage}: remote-828 [--host HOST] [--port PORT] [--serial SERIAL] {name}{options}{output_option}\n\n{description}{details}{output_details}\n\n{}",
        connection(locale)
    )
}
