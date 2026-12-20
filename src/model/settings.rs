//! Application settings, stored per user (see
//! `specs/E4-Show_Files/DataStructure.md`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::file::{FileError, parse, write_atomic};

/// Per-user application settings; not part of a show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Settings {
    /// The show file that was opened or saved last.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_show_path: Option<PathBuf>,
    pub auto_save: bool,
    pub theme: ThemePreference,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            last_show_path: None,
            auto_save: true,
            theme: ThemePreference::default(),
        }
    }
}

/// Which theme the application shows (E1 F4 S1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemePreference {
    /// Follow the appearance of the operating system.
    Auto,
    #[default]
    Dark,
    Light,
}

impl Settings {
    /// The settings file in the platform's configuration folder, e.g.
    /// `~/.config/lasergraph-show-control/settings.toml` on Linux.
    pub fn default_path() -> Option<PathBuf> {
        dirs::config_dir().map(|dir| dir.join("lasergraph-show-control").join("settings.toml"))
    }

    /// Reads the settings at `path`; a missing file yields the defaults.
    pub fn load(path: &Path) -> Result<Self, FileError> {
        match fs::read_to_string(path) {
            Ok(text) => parse(&text),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error.into()),
        }
    }

    /// Writes the settings to `path`, creating its folder if needed.
    pub fn save(&self, path: &Path) -> Result<(), FileError> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let text = toml::to_string(self).expect("settings always serialize to TOML");
        write_atomic(path, &text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let settings = Settings::default();
        assert_eq!(settings.last_show_path, None);
        assert!(settings.auto_save);
        assert_eq!(settings.theme, ThemePreference::Dark);
    }

    #[test]
    fn missing_file_yields_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::load(&dir.path().join("settings.toml")).unwrap();
        assert_eq!(settings, Settings::default());
    }

    #[test]
    fn missing_fields_use_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.toml");
        fs::write(&path, "last_show_path = \"/shows/a.lgshow\"\n").unwrap();
        let settings = Settings::load(&path).unwrap();
        assert_eq!(
            settings.last_show_path,
            Some(PathBuf::from("/shows/a.lgshow"))
        );
        assert!(settings.auto_save);
    }

    #[test]
    fn save_and_load() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("settings.toml");
        let settings = Settings {
            last_show_path: Some(dir.path().join("summer.lgshow")),
            auto_save: false,
            theme: ThemePreference::Auto,
        };
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path).unwrap(), settings);
    }

    #[test]
    fn theme_is_stored_in_lowercase() {
        let settings = Settings {
            theme: ThemePreference::Light,
            ..Settings::default()
        };
        let text = toml::to_string(&settings).unwrap();
        assert!(text.contains("theme = \"light\""), "{text}");
    }

    #[test]
    fn unreadable_settings_fail() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.toml");
        fs::write(&path, "auto_save = \"yes\"\n").unwrap();
        assert!(matches!(Settings::load(&path), Err(FileError::Parse(_))));
    }
}
