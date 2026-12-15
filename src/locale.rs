use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

use crate::{command::OutputSource, theme::Theme};

const CONFIG_FILE: &str = "remote-828.toml";
const LEGACY_CONFIG_FILE: &str = "remote-28.toml";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    En,
    Fr,
    Es,
    De,
}

impl Locale {
    pub fn from_tag(tag: &str) -> Self {
        let language = tag
            .split(['_', '-', '.', '@'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        match language.as_str() {
            "fr" => Self::Fr,
            "es" => Self::Es,
            "de" => Self::De,
            _ => Self::En,
        }
    }
    pub fn detect_from(all: Option<&str>, messages: Option<&str>, lang: Option<&str>) -> Self {
        all.filter(|v| !v.is_empty())
            .or_else(|| messages.filter(|v| !v.is_empty()))
            .or_else(|| lang.filter(|v| !v.is_empty()))
            .map(Self::from_tag)
            .unwrap_or(Self::En)
    }
    pub fn config_path(home: Option<&Path>) -> Option<PathBuf> {
        home.map(|p| p.join(".config").join(CONFIG_FILE))
    }
    pub fn ensure_config_at(path: &Path) -> io::Result<()> {
        let parent = path.parent().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "config path has no parent")
        })?;
        fs::create_dir_all(parent)?;
        let mut file = match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
        {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => return Ok(()),
            Err(error) => return Err(error),
        };
        file.write_all(
            b"# Language: en, fr, es, or de. If unset, the system language is used.\n# language = \"fr\"\n# Outputs to show and cycle through. Uncomment and edit to customize.\n# outputs = [\"monitors12\", \"headphones1\", \"headphones2\", \"line34\", \"line56\", \"line78\", \"line910\"]\n# Theme is selected with t in the app; available: motu-midnight, dracula, nord, gruvbox-dark, tokyo-night.\n",
        )
    }
    pub fn ensure_config_file() -> io::Result<()> {
        let home = env::var_os("HOME")
            .or_else(|| env::var_os("USERPROFILE"))
            .filter(|home| !home.is_empty())
            .map(PathBuf::from);
        if let Some(path) = Self::config_path(home.as_deref()) {
            let legacy_path = path.with_file_name(LEGACY_CONFIG_FILE);
            migrate_legacy_config(&legacy_path, &path)?;
            Self::ensure_config_at(&path)?;
        }
        Ok(())
    }
    pub fn enabled_outputs(contents: &str) -> Option<[bool; OutputSource::ALL.len()]> {
        let mut lines = contents.lines();
        let mut value = lines
            .find(|line| {
                line.split_once('=')
                    .is_some_and(|(key, _)| key.trim() == "outputs")
            })?
            .split_once('=')?
            .1
            .split('#')
            .next()?
            .trim()
            .to_owned();
        while !value.contains(']') {
            value.push(' ');
            value.push_str(lines.next()?.split('#').next()?.trim());
        }
        let value = value.trim().strip_prefix('[')?.strip_suffix(']')?;
        let mut enabled = [false; OutputSource::ALL.len()];
        for item in value.split(',') {
            let id = item.trim().trim_matches(['"', '\'']);
            if let Some(source) = OutputSource::ALL
                .into_iter()
                .find(|source| source.id().eq_ignore_ascii_case(id))
            {
                enabled[source.index()] = true;
            }
        }
        enabled.iter().any(|value| *value).then_some(enabled)
    }
    pub fn load_enabled_outputs() -> [bool; OutputSource::ALL.len()] {
        let home = env::var_os("HOME")
            .or_else(|| env::var_os("USERPROFILE"))
            .filter(|home| !home.is_empty())
            .map(PathBuf::from);
        Self::config_path(home.as_deref())
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|contents| Self::enabled_outputs(&contents))
            .unwrap_or([true; OutputSource::ALL.len()])
    }
    pub fn theme_from_config(contents: &str) -> Option<Theme> {
        for line in contents.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            if key.trim() == "theme" {
                let value = value.split('#').next()?.trim().trim_matches(['"', '\'']);
                return Theme::from_id(value);
            }
        }
        None
    }
    pub fn load_theme() -> Option<Theme> {
        let home = env::var_os("HOME")
            .or_else(|| env::var_os("USERPROFILE"))
            .filter(|home| !home.is_empty())
            .map(PathBuf::from);
        Self::config_path(home.as_deref())
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|contents| Self::theme_from_config(&contents))
    }
    pub fn save_theme_at(path: &Path, theme: Theme) -> io::Result<()> {
        let mut contents = match fs::read_to_string(path) {
            Ok(contents) => contents,
            Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(error),
        };
        let setting = format!("theme = \"{}\"", theme.id());
        if let Some(line_index) = contents.lines().position(|line| {
            line.split_once('=')
                .is_some_and(|(key, _)| key.trim() == "theme")
        }) {
            let mut lines = contents.lines().collect::<Vec<_>>();
            lines[line_index] = &setting;
            contents = lines.join("\n");
            contents.push('\n');
        } else {
            if !contents.is_empty() && !contents.ends_with('\n') {
                contents.push('\n');
            }
            contents.push_str(&setting);
            contents.push('\n');
        }
        write_config_at(path, &contents)
    }
    pub fn save_theme(theme: Theme) -> io::Result<()> {
        let home = env::var_os("HOME")
            .or_else(|| env::var_os("USERPROFILE"))
            .filter(|home| !home.is_empty())
            .map(PathBuf::from);
        if let Some(path) = Self::config_path(home.as_deref()) {
            Self::save_theme_at(&path, theme)?;
        }
        Ok(())
    }
    pub fn save_enabled_outputs_at(
        path: &Path,
        enabled: [bool; OutputSource::ALL.len()],
    ) -> io::Result<()> {
        if !enabled.iter().any(|value| *value) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "at least one output must be enabled",
            ));
        }
        let mut contents = match fs::read_to_string(path) {
            Ok(contents) => contents,
            Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(error),
        };
        let list = OutputSource::ALL
            .into_iter()
            .filter(|source| enabled[source.index()])
            .map(|source| format!("\"{}\"", source.id()))
            .collect::<Vec<_>>()
            .join(", ");
        let setting = format!("outputs = [{list}]");
        if let Some(line_index) = contents.lines().position(|line| {
            line.split_once('=')
                .is_some_and(|(key, _)| key.trim() == "outputs")
        }) {
            let lines = contents.lines().collect::<Vec<_>>();
            let mut end_index = line_index;
            let value = lines[line_index]
                .split_once('=')
                .map_or("", |(_, value)| value.trim());
            if value.starts_with('[') && !value.contains(']') {
                end_index = (line_index + 1..lines.len())
                    .find(|index| {
                        lines[*index]
                            .split('#')
                            .next()
                            .is_some_and(|line| line.contains(']'))
                    })
                    .unwrap_or(line_index);
            }
            contents = lines
                .into_iter()
                .enumerate()
                .filter_map(|(index, line)| {
                    if index == line_index {
                        Some(setting.as_str())
                    } else if (line_index..=end_index).contains(&index) {
                        None
                    } else {
                        Some(line)
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            contents.push('\n');
        } else {
            if !contents.is_empty() && !contents.ends_with('\n') {
                contents.push('\n');
            }
            contents.push_str(&setting);
            contents.push('\n');
        }
        write_config_at(path, &contents)
    }
    pub fn save_enabled_outputs(enabled: [bool; OutputSource::ALL.len()]) -> io::Result<()> {
        let home = env::var_os("HOME")
            .or_else(|| env::var_os("USERPROFILE"))
            .filter(|home| !home.is_empty())
            .map(PathBuf::from);
        if let Some(path) = Self::config_path(home.as_deref()) {
            Self::save_enabled_outputs_at(&path, enabled)?;
        }
        Ok(())
    }
    pub fn from_config(contents: &str) -> Option<Self> {
        for line in contents.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            if key.trim() == "language" {
                let value = value.split('#').next()?.trim().trim_matches(['"', '\'']);
                return match value.to_ascii_lowercase().as_str() {
                    "fr" => Some(Self::Fr),
                    "en" => Some(Self::En),
                    "es" => Some(Self::Es),
                    "de" => Some(Self::De),
                    _ => None,
                };
            }
        }
        None
    }
    pub fn current() -> Self {
        static CURRENT: std::sync::OnceLock<Locale> = std::sync::OnceLock::new();
        *CURRENT.get_or_init(|| {
            let autodetect = Self::detect_from(
                env::var("LC_ALL").ok().as_deref(),
                env::var("LC_MESSAGES").ok().as_deref(),
                env::var("LANG").ok().as_deref(),
            );
            let path = Self::config_path(env::var_os("HOME").as_deref().map(Path::new));
            path.and_then(|p| fs::read_to_string(p).ok())
                .and_then(|s| Self::from_config(&s))
                .unwrap_or(autodetect)
        })
    }
    pub fn text(self, key: &'static str) -> &'static str {
        let index = match self {
            Self::En => 0,
            Self::Fr => 1,
            Self::Es => 2,
            Self::De => 3,
        };
        let entries: &[(&str, [&str; 4])] = &[
            (
                "CONNECTING",
                [
                    "Connecting to CueMix 5: {URL}",
                    "Connexion à CueMix 5 : {URL}",
                    "Conectando a CueMix 5: {URL}",
                    "Verbindung zu CueMix 5: {URL}",
                ],
            ),
            (
                "CONNECTED",
                [
                    "Connected to CueMix 5.",
                    "Connecté à CueMix 5.",
                    "Conectado a CueMix 5.",
                    "Mit CueMix 5 verbunden.",
                ],
            ),
            (
                "WAITING_VOLUME",
                [
                    "Connected. Waiting for volume {SOURCE} (timeout 10 s)…",
                    "Connecté. Attente du volume {SOURCE} (délai de 10 s)…",
                    "Conectado. Esperando el volumen de {SOURCE} (tiempo límite: 10 s)…",
                    "Verbunden. Warte auf Lautstärke von {SOURCE} (Zeitlimit 10 s)…",
                ],
            ),
            (
                "TIMEOUT_VOLUME",
                [
                    "No volume state received for {SOURCE} in 10 seconds; check CueMix 5 and the WebSocket address",
                    "Aucun état de volume reçu pour {SOURCE} en 10 secondes ; vérifiez CueMix 5 et l’adresse WebSocket",
                    "No se recibió el estado del volumen de {SOURCE} en 10 segundos; compruebe CueMix 5 y la dirección WebSocket",
                    "Innerhalb von 10 Sekunden kein Lautstärkestatus für {SOURCE} empfangen; prüfen Sie CueMix 5 und die WebSocket-Adresse",
                ],
            ),
            (
                "TRACE_RAW",
                [
                    "Listening for WebSocket frames; press Ctrl+C to stop.",
                    "Capture des trames WebSocket ; Ctrl+C pour arrêter.",
                    "Capturando tramas WebSocket; Ctrl+C para detener.",
                    "WebSocket-Frames werden empfangen; Strg+C zum Beenden.",
                ],
            ),
            (
                "RX_BINARY",
                [
                    "RX BINARY",
                    "RÉCEPTION BINAIRE",
                    "RECEPCIÓN BINARIA",
                    "EMPFANG BINÄR",
                ],
            ),
            (
                "RX_TEXT",
                [
                    "RX TEXT",
                    "RÉCEPTION TEXTE",
                    "RECEPCIÓN DE TEXTO",
                    "EMPFANG TEXT",
                ],
            ),
            ("RX_EVENT", ["RX EVENT", "ÉVÉNEMENT", "EVENTO", "EREIGNIS"]),
            (
                "UNKNOWN_PARAM",
                [
                    "UNKNOWN PARAMETER",
                    "PARAMÈTRE INCONNU",
                    "PARÁMETRO DESCONOCIDO",
                    "UNBEKANNTER PARAMETER",
                ],
            ),
            ("MUTE_LABEL", ["MUTE", "MUET", "SILENCIO", "STUMM"]),
            (
                "VOLUME_LABEL",
                ["VOLUME", "VOLUME", "VOLUMEN", "LAUTSTÄRKE"],
            ),
            ("POSSIBLE", ["POSSIBLE", "POSSIBLE", "POSIBLE", "MÖGLICHER"]),
            (
                "UNKNOWN_ARG",
                [
                    "unknown argument: {ARG}; use --help for help",
                    "argument inconnu : {ARG} ; utilisez --help pour l’aide",
                    "argumento desconocido: {ARG}; use --help para obtener ayuda",
                    "unbekanntes Argument: {ARG}; verwenden Sie --help für Hilfe",
                ],
            ),
            (
                "MISSING_OPTION",
                [
                    "missing value for {OPTION}",
                    "valeur manquante pour {OPTION}",
                    "falta un valor para {OPTION}",
                    "Wert für {OPTION} fehlt",
                ],
            ),
            (
                "BAD_HOST_SERIAL",
                [
                    "host and serial number must be set without slashes",
                    "l’hôte et le numéro de série doivent être renseignés sans barre oblique",
                    "el host y el número de serie no deben contener barras",
                    "Host und Seriennummer müssen ohne Schrägstriche angegeben werden",
                ],
            ),
            (
                "TRACE_EVENTS",
                [
                    "Listening for five-byte parameter-event candidates; press Ctrl+C to stop.",
                    "Capture des événements candidats de cinq octets ; Ctrl+C pour arrêter.",
                    "Capturando eventos candidatos de cinco bytes; Ctrl+C para detener.",
                    "Fünf Byte lange Parameterereignisse werden empfangen; Strg+C zum Beenden.",
                ],
            ),
            (
                "PANELS",
                [
                    "OUTPUTS · ↑↓ then Enter · Esc",
                    "PANNEAUX · ↑↓ puis Entrée · Esc",
                    "SALIDAS · ↑↓ y Enter · Esc",
                    "AUSGÄNGE · ↑↓ dann Enter · Esc",
                ],
            ),
            (
                "PICKER_HELP",
                [
                    "OUTPUTS · Space toggle · Enter apply · Esc cancel",
                    "SORTIES · Espace coche · Entrée valide · Esc annule",
                    "SALIDAS · Espacio marca · Intro aplica · Esc cancela",
                    "AUSGÄNGE · Leertaste wählt · Enter speichert · Esc zurück",
                ],
            ),
            (
                "THEME_TITLE",
                [
                    "COLOR THEMES",
                    "THÈMES DE COULEUR",
                    "TEMAS DE COLOR",
                    "FARBTHEMEN",
                ],
            ),
            (
                "THEME_HELP",
                [
                    "↑/↓ preview · Enter apply · Esc cancel",
                    "↑/↓ aperçu · Entrée valide · Esc annule",
                    "↑/↓ vista previa · Intro aplica · Esc cancela",
                    "↑/↓ Vorschau · Enter wählen · Esc abbrechen",
                ],
            ),
            ("VOLUME", ["VOLUME", "VOLUME", "VOLUMEN", "LAUTSTÄRKE"]),
            (
                "COMMANDES",
                ["CONTROLS", "COMMANDES", "CONTROLES", "STEUERUNG"],
            ),
            (
                "ÉCRAN 828",
                ["828 DISPLAY", "ÉCRAN 828", "PANTALLA 828", "828-ANZEIGE"],
            ),
            (
                "CASQUES",
                ["HEADPHONES", "CASQUES", "AURICULARES", "KOPFHÖRER"],
            ),
            ("ENTRÉE", ["INPUT", "ENTRÉE", "ENTRADA", "EINGANG"]),
            ("SORTIE", ["OUTPUT", "SORTIE", "SALIDA", "AUSGANG"]),
            ("MUET", ["MUTE", "MUET", "SILENCIO", "STUMM"]),
            ("OUI", ["ON", "OUI", "SÍ", "AN"]),
            ("NON", ["OFF", "NON", "NO", "AUS"]),
            (
                "ÉTAT INCONNU",
                [
                    "UNKNOWN STATE",
                    "ÉTAT INCONNU",
                    "ESTADO DESCONOCIDO",
                    "UNBEKANNTER STATUS",
                ],
            ),
            (
                "NON DISPONIBLE",
                [
                    "UNAVAILABLE",
                    "NON DISPONIBLE",
                    "NO DISPONIBLE",
                    "NICHT VERFÜGBAR",
                ],
            ),
            ("STÉRÉO", ["STEREO", "STÉRÉO", "ESTÉREO", "STEREO"]),
            (
                "SON ACTIF",
                ["SOUND ON", "SON ACTIF", "SONIDO ACTIVO", "TON AKTIV"],
            ),
            ("MONO", ["MONO", "MONO", "MONO", "MONO"]),
            ("N/D", ["N/A", "N/D", "N/D", "N/V"]),
            (
                "UNKNOWN ID",
                [
                    "UNKNOWN ID",
                    "ID À TROUVER",
                    "ID DESCONOCIDO",
                    "UNBEKANNTE ID",
                ],
            ),
            (
                "SENT",
                [
                    "Command sent: {STATUS}.",
                    "Commande envoyée : {STATUS}.",
                    "Comando enviado: {STATUS}.",
                    "Befehl gesendet: {STATUS}.",
                ],
            ),
            (
                "LIMIT",
                [
                    "Limit reached (trim {TRIM}/100); no command sent.",
                    "Limite atteinte (trim {TRIM}/100), aucune commande envoyée.",
                    "Límite alcanzado (trim {TRIM}/100); no se envió ningún comando.",
                    "Grenze erreicht (Trim {TRIM}/100); kein Befehl gesendet.",
                ],
            ),
            (
                "CONFIRMED",
                [
                    "{SOURCE}: {DB} dB (trim {TRIM}/100).",
                    "{SOURCE} : {DB} dB (trim {TRIM}/100).",
                    "{SOURCE}: {DB} dB (trim {TRIM}/100).",
                    "{SOURCE}: {DB} dB (Trim {TRIM}/100).",
                ],
            ),
            (
                "NO_CONFIRMATION",
                [
                    "No confirmation received (command was still sent).",
                    "Pas de confirmation reçue (commande envoyée tout de même).",
                    "No se recibió confirmación (el comando sí se envió).",
                    "Keine Bestätigung erhalten (Befehl wurde trotzdem gesendet).",
                ],
            ),
            (
                "VOLUME_UNAVAILABLE",
                [
                    "Volume adjustment is not available for {SOURCE}: mapping not verified.",
                    "Réglage du volume non disponible pour {SOURCE} : mapping non vérifié.",
                    "El ajuste del volumen no está disponible para {SOURCE}: mapping no verificado.",
                    "Lautstärkeregelung für {SOURCE} nicht verfügbar: Mapping nicht verifiziert.",
                ],
            ),
            (
                "ALIGN_LINE",
                [
                    "{PAIR}: {L} / {R} dB | [A] align at {DB} dB",
                    "{PAIR}: {L} / {R} dB | [A] aligner à {DB} dB",
                    "{PAIR}: {L} / {R} dB | [A] igualar a {DB} dB",
                    "{PAIR}: {L} / {R} dB | [A] beide auf {DB} dB",
                ],
            ),
            (
                "UNKNOWN_VOLUME",
                [
                    "Volume for {SOURCE} is unknown; waiting for CueMix.",
                    "Volume {SOURCE} inconnu : attente CueMix.",
                    "Se desconoce el volumen de {SOURCE}; esperando a CueMix.",
                    "Lautstärke für {SOURCE} unbekannt; warte auf CueMix.",
                ],
            ),
            (
                "UNKNOWN_MUTE",
                [
                    "Mute state for {SOURCE} is unknown; waiting for CueMix.",
                    "Mute {SOURCE} inconnu : attente de l’état CueMix.",
                    "Se desconoce el silencio de {SOURCE}; esperando a CueMix.",
                    "Stummschaltung für {SOURCE} unbekannt; warte auf CueMix.",
                ],
            ),
            (
                "MONO_UNAVAILABLE",
                [
                    "Mono is unavailable for {SOURCE}: CueMix parameter not identified.",
                    "Mono non disponible pour {SOURCE} : paramètre CueMix non identifié.",
                    "Mono no está disponible para {SOURCE}: parámetro de CueMix no identificado.",
                    "Mono für {SOURCE} nicht verfügbar: CueMix-Parameter nicht erkannt.",
                ],
            ),
            (
                "SAVE_PANEL_ERROR",
                [
                    "Could not save selected output: {ERROR}",
                    "Impossible d’enregistrer le panneau : {ERROR}",
                    "No se pudo guardar el panel seleccionado: {ERROR}",
                    "Ausgewählten Ausgang konnte nicht gespeichert werden: {ERROR}",
                ],
            ),
            (
                "SAVE_THEME_ERROR",
                [
                    "Could not save theme: {ERROR}",
                    "Impossible d’enregistrer le thème : {ERROR}",
                    "No se pudo guardar el tema: {ERROR}",
                    "Theme konnte nicht gespeichert werden: {ERROR}",
                ],
            ),
            (
                "WEBSOCKET_CLOSED",
                [
                    "WebSocket connection closed",
                    "Connexion WebSocket fermée",
                    "Conexión WebSocket cerrada",
                    "WebSocket-Verbindung geschlossen",
                ],
            ),
            (
                "UNEXPECTED_MONITOR_VALUE",
                [
                    "Unexpected {SOURCE} value: {VALUE}",
                    "Valeur inattendue pour {SOURCE} : {VALUE}",
                    "Valor inesperado de {SOURCE}: {VALUE}",
                    "Unerwarteter Wert für {SOURCE}: {VALUE}",
                ],
            ),
            (
                "CONFIRMATION_ERROR",
                [
                    "Error while waiting for confirmation: {ERROR}",
                    "Erreur en attente de confirmation : {ERROR}",
                    "Error al esperar la confirmación: {ERROR}",
                    "Fehler beim Warten auf Bestätigung: {ERROR}",
                ],
            ),
            (
                "CONNECTION_CLOSED",
                [
                    "CueMix closed the connection: {FRAME:?}",
                    "CueMix a fermé la connexion : {FRAME:?}",
                    "CueMix cerró la conexión: {FRAME:?}",
                    "CueMix hat die Verbindung geschlossen: {FRAME:?}",
                ],
            ),
            (
                "UNKNOWN_MONO",
                [
                    "Mono state for {SOURCE} is unknown; waiting for CueMix.",
                    "Mono {SOURCE} inconnu : attente de l’état CueMix.",
                    "Se desconoce el mono de {SOURCE}; esperando a CueMix.",
                    "Mono-Status für {SOURCE} unbekannt; warte auf CueMix.",
                ],
            ),
        ];
        entries
            .iter()
            .find(|(source, _)| *source == key)
            .map(|(_, values)| values[index])
            .unwrap_or(key)
    }
}

fn migrate_legacy_config(legacy: &Path, current: &Path) -> io::Result<()> {
    if current.exists() {
        return Ok(());
    }
    match fs::rename(legacy, current) {
        Ok(()) => Ok(()),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::AlreadyExists
            ) =>
        {
            Ok(())
        }
        Err(error) => Err(error),
    }
}

fn write_config_at(path: &Path, contents: &str) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "config path has no parent"))?;
    fs::create_dir_all(parent)?;
    let temp_path = path.with_extension(format!("tmp-{}", std::process::id()));
    let result = (|| {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp_path, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_CONFIG: AtomicU64 = AtomicU64::new(0);

    #[test]
    fn creates_default_config_without_overwriting_user_settings() {
        let id = NEXT_CONFIG.fetch_add(1, Ordering::Relaxed);
        let path = env::temp_dir()
            .join(format!("remote-828-locale-{}-{id}", std::process::id()))
            .join(".config")
            .join("remote-828.toml");
        Locale::ensure_config_at(&path).unwrap();
        let default_contents = fs::read_to_string(&path).unwrap();
        assert!(default_contents.contains("# language = \"fr\""));
        assert_eq!(Locale::from_config(&default_contents), None);

        fs::write(&path, "language = \"es\"\n").unwrap();
        Locale::ensure_config_at(&path).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "language = \"es\"\n");
        fs::remove_dir_all(path.ancestors().nth(2).unwrap()).unwrap();
    }

    #[test]
    fn migrates_old_config_name_without_overwriting_new_config() {
        let id = NEXT_CONFIG.fetch_add(1, Ordering::Relaxed);
        let directory =
            env::temp_dir().join(format!("remote-828-migration-{}-{id}", std::process::id()));
        let old_path = directory.join("remote-28.toml");
        let new_path = directory.join("remote-828.toml");
        fs::create_dir_all(&directory).unwrap();
        fs::write(&old_path, "language = \"fr\"\n").unwrap();
        migrate_legacy_config(&old_path, &new_path).unwrap();
        assert_eq!(
            fs::read_to_string(&new_path).unwrap(),
            "language = \"fr\"\n"
        );
        assert!(!old_path.exists());

        fs::write(&old_path, "old config").unwrap();
        migrate_legacy_config(&old_path, &new_path).unwrap();
        assert_eq!(
            fs::read_to_string(&new_path).unwrap(),
            "language = \"fr\"\n"
        );
        assert!(old_path.exists());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn precedence_and_normalization() {
        assert_eq!(
            Locale::detect_from(Some("fr_CA.UTF-8"), Some("de"), Some("es")),
            Locale::Fr
        );
        assert_eq!(
            Locale::detect_from(None, Some("es_MX"), Some("de")),
            Locale::Es
        );
        assert_eq!(Locale::detect_from(None, None, Some("de_DE")), Locale::De);
        assert_eq!(
            Locale::detect_from(Some("C"), Some("es"), Some("fr")),
            Locale::En
        );
        assert_eq!(
            Locale::detect_from(None, None, Some("pt_BR.UTF-8")),
            Locale::En
        );
    }
    #[test]
    fn config_override_and_invalid_fallback() {
        assert_eq!(Locale::from_config("language = \"fr\""), Some(Locale::Fr));
        assert_eq!(Locale::from_config("language = \"en\""), Some(Locale::En));
        assert_eq!(Locale::from_config("language = \"es\""), Some(Locale::Es));
        assert_eq!(Locale::from_config("language = \"de\""), Some(Locale::De));
        assert_eq!(Locale::from_config("language = \"xx\""), None);
        assert_eq!(Locale::from_config("# none"), None);
        assert_eq!(
            Locale::theme_from_config("theme = \"dracula\" # comment"),
            Some(Theme::Dracula)
        );
        assert_eq!(Locale::theme_from_config("theme = \"unknown\""), None);
    }
    #[test]
    fn parses_and_persists_selected_themes_without_losing_other_settings() {
        let source = "language = \"de\"\noutputs = [\"monitors12\"]\n";
        let id = NEXT_CONFIG.fetch_add(1, Ordering::Relaxed);
        let path = env::temp_dir()
            .join(format!("remote-828-theme-{}-{id}", std::process::id()))
            .join(".config")
            .join("remote-828.toml");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, source).unwrap();
        Locale::save_theme_at(&path, Theme::Nord).unwrap();
        let saved = fs::read_to_string(&path).unwrap();
        assert_eq!(
            saved,
            "language = \"de\"\noutputs = [\"monitors12\"]\ntheme = \"nord\"\n"
        );
        assert_eq!(Locale::theme_from_config(&saved), Some(Theme::Nord));
        Locale::save_theme_at(&path, Theme::Dracula).unwrap();
        let updated = fs::read_to_string(&path).unwrap();
        assert_eq!(updated.matches("theme =").count(), 1);
        assert_eq!(Locale::theme_from_config(&updated), Some(Theme::Dracula));
        fs::remove_dir_all(path.ancestors().nth(2).unwrap()).unwrap();
    }

    #[test]
    fn parses_and_persists_enabled_outputs_without_losing_language_setting() {
        let source = "language = \"de\"\noutputs = [\n  \"monitors12\",\n  \"headphones2\",\n]\n";
        assert_eq!(
            Locale::enabled_outputs(source),
            Some([true, false, true, false, false, false, false])
        );
        assert_eq!(
            Locale::enabled_outputs("outputs = [\n  \"monitors12\",\n  \"headphones1\",\n]\n"),
            Some([true, true, false, false, false, false, false])
        );
        assert_eq!(
            Locale::enabled_outputs(
                r#"outputs = ["monitors12", "headphones1", "headphones2", "line34"]"#
            ),
            Some([true, true, true, true, false, false, false])
        );
        assert_eq!(Locale::enabled_outputs("outputs = []"), None);

        let id = NEXT_CONFIG.fetch_add(1, Ordering::Relaxed);
        let path = env::temp_dir()
            .join(format!("remote-828-outputs-{}-{id}", std::process::id()))
            .join(".config")
            .join("remote-828.toml");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, source).unwrap();
        Locale::save_enabled_outputs_at(&path, [false, true, true, true, true, true, true])
            .unwrap();
        let saved = fs::read_to_string(&path).unwrap();
        assert_eq!(
            saved,
            "language = \"de\"\noutputs = [\"headphones1\", \"headphones2\", \"line34\", \"line56\", \"line78\", \"line910\"]\n"
        );
        assert_eq!(
            Locale::enabled_outputs(&saved),
            Some([false, true, true, true, true, true, true])
        );
        assert!(Locale::save_enabled_outputs_at(&path, [false; 7]).is_err());
        fs::remove_dir_all(path.ancestors().nth(2).unwrap()).unwrap();
    }

    #[test]
    fn config_location() {
        assert_eq!(
            Locale::config_path(Some(Path::new("/home/u"))),
            Some(PathBuf::from("/home/u/.config/remote-828.toml"))
        );
    }
}
