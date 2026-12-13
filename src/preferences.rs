use std::{env, fs, io, path::PathBuf};

use crate::{command::OutputSource, theme::Theme};

const APP_DIRECTORY: &str = "remote-828";
const STATE_FILE: &str = "last-output";
const THEME_FILE: &str = "theme";

fn state_directory() -> Option<PathBuf> {
    let xdg_state_home = env::var_os("XDG_STATE_HOME")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from);
    let home = env::var_os("HOME")
        .or_else(|| env::var_os("USERPROFILE"))
        .filter(|home| !home.is_empty())
        .map(PathBuf::from);

    #[cfg(target_os = "macos")]
    let platform_state_home = home
        .as_ref()
        .map(|path| path.join("Library").join("Application Support"));
    #[cfg(target_os = "windows")]
    let platform_state_home = env::var_os("LOCALAPPDATA")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from);
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let platform_state_home: Option<PathBuf> = None;

    state_directory_from(xdg_state_home, platform_state_home, home)
}

fn state_directory_from(
    xdg_state_home: Option<PathBuf>,
    platform_state_home: Option<PathBuf>,
    home: Option<PathBuf>,
) -> Option<PathBuf> {
    xdg_state_home
        .or(platform_state_home)
        .map(|path| path.join(APP_DIRECTORY))
        .or_else(|| home.map(|path| path.join(".local").join("state").join(APP_DIRECTORY)))
}

fn source_identifier(source: OutputSource) -> &'static str {
    match source {
        OutputSource::Monitor => "monitor",
        OutputSource::Headphones1 => "headphones1",
        OutputSource::Headphones2 => "headphones2",
    }
}

fn parse_source_identifier(value: &str) -> Option<OutputSource> {
    match value.trim() {
        "monitor" => Some(OutputSource::Monitor),
        "headphones1" => Some(OutputSource::Headphones1),
        "headphones2" => Some(OutputSource::Headphones2),
        _ => None,
    }
}

fn load_from(path: &std::path::Path) -> Option<OutputSource> {
    let contents = fs::read_to_string(path).ok()?;
    parse_source_identifier(&contents)
}

fn source_or_default(source: Option<OutputSource>) -> OutputSource {
    source.unwrap_or(OutputSource::Monitor)
}

pub fn load_last_selected_source() -> OutputSource {
    source_or_default(
        state_directory().and_then(|directory| load_from(&directory.join(STATE_FILE))),
    )
}

pub fn load_legacy_theme() -> Option<Theme> {
    state_directory()
        .and_then(|directory| fs::read_to_string(directory.join(THEME_FILE)).ok())
        .and_then(|value| Theme::from_id(&value))
}

pub fn remove_legacy_theme() -> io::Result<()> {
    let Some(directory) = state_directory() else {
        return Ok(());
    };
    match fs::remove_file(directory.join(THEME_FILE)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn save_to(path: &std::path::Path, source: OutputSource) -> io::Result<()> {
    save_text_to(path, source_identifier(source))
}

fn save_text_to(path: &std::path::Path, value: &str) -> io::Result<()> {
    let directory = path.parent().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "preference path has no parent")
    })?;
    fs::create_dir_all(directory)?;
    fs::write(path, format!("{value}\n"))
}

pub fn save_last_selected_source(source: OutputSource) -> io::Result<()> {
    let Some(directory) = state_directory() else {
        return Ok(());
    };
    save_to(&directory.join(STATE_FILE), source)
}

#[cfg(test)]
mod tests {
    use super::{
        load_from, parse_source_identifier, save_text_to, save_to, source_or_default,
        state_directory_from,
    };
    use crate::{command::OutputSource, theme::Theme};
    use std::{
        fs,
        sync::atomic::{AtomicU64, Ordering},
    };

    static NEXT_TEST_DIRECTORY: AtomicU64 = AtomicU64::new(0);

    fn temporary_preference_path() -> std::path::PathBuf {
        let id = NEXT_TEST_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir()
            .join(format!(
                "remote-828-preferences-{}-{id}",
                std::process::id()
            ))
            .join("last-output")
    }

    #[test]
    fn persists_each_theme_identifier_for_legacy_state_migration() {
        for theme in crate::theme::THEMES {
            let path = temporary_preference_path().with_file_name("theme");
            save_text_to(&path, theme.id()).unwrap();
            let loaded = fs::read_to_string(&path).unwrap();
            assert_eq!(Theme::from_id(&loaded), Some(theme));
            fs::remove_dir_all(path.parent().unwrap()).unwrap();
        }
    }

    #[test]
    fn persists_each_output_selection() {
        for source in [
            OutputSource::Monitor,
            OutputSource::Headphones1,
            OutputSource::Headphones2,
        ] {
            let path = temporary_preference_path();
            save_to(&path, source).unwrap();
            assert_eq!(load_from(&path), Some(source));
            fs::remove_dir_all(path.parent().unwrap()).unwrap();
        }
    }

    #[test]
    fn state_paths_use_xdg_then_platform_then_home_fallback() {
        assert_eq!(
            state_directory_from(
                Some(std::path::PathBuf::from("/xdg-state")),
                Some(std::path::PathBuf::from("/platform-state")),
                Some(std::path::PathBuf::from("/home/user")),
            ),
            Some(std::path::PathBuf::from("/xdg-state/remote-828")),
        );
        assert_eq!(
            state_directory_from(
                None,
                Some(std::path::PathBuf::from("/platform-state")),
                Some(std::path::PathBuf::from("/home/user")),
            ),
            Some(std::path::PathBuf::from("/platform-state/remote-828")),
        );
        assert_eq!(
            state_directory_from(None, None, Some(std::path::PathBuf::from("/home/user"))),
            Some(std::path::PathBuf::from(
                "/home/user/.local/state/remote-828"
            )),
        );
        assert_eq!(state_directory_from(None, None, None), None);
    }

    #[test]
    fn invalid_or_unknown_preference_is_ignored() {
        assert_eq!(parse_source_identifier("not-an-output"), None);
        assert_eq!(parse_source_identifier(""), None);
        assert_eq!(source_or_default(None), OutputSource::Monitor);
    }
}
