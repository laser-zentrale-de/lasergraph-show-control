//! Reading and writing TOML files.

use std::fmt;
use std::fs;
use std::io::{self, Write as _};
use std::path::Path;

/// Why a show file or the settings file could not be read or written.
#[derive(Debug)]
pub enum FileError {
    /// The file could not be read or written.
    Io(io::Error),
    /// The file is not valid TOML or a field has the wrong type.
    Parse(String),
    /// The file has a newer format version than this application supports.
    UnsupportedVersion(i64),
    /// A field is out of its limits or a reference does not resolve.
    Invalid(String),
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "{error}"),
            Self::Parse(message) => write!(f, "invalid file: {message}"),
            Self::UnsupportedVersion(version) => write!(
                f,
                "file version {version} is newer than this application supports"
            ),
            Self::Invalid(message) => write!(f, "invalid file: {message}"),
        }
    }
}

impl std::error::Error for FileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for FileError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Parses TOML; the error names the line and the cause on a single line.
pub(super) fn parse<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, FileError> {
    toml::from_str(text).map_err(|error| {
        let message = error.message().trim_end();
        let message = match error.span() {
            Some(span) => {
                let line = text[..span.start.min(text.len())].lines().count().max(1);
                format!("line {line}: {message}")
            }
            None => message.to_string(),
        };
        FileError::Parse(message)
    })
}

/// Writes `contents` to `path` so that an interrupted write never leaves a
/// partially written file: it writes a temporary file next to `path` and then
/// replaces `path` with it.
pub(super) fn write_atomic(path: &Path, contents: &str) -> Result<(), FileError> {
    let mut tmp_name = path.file_name().unwrap_or_default().to_os_string();
    tmp_name.push(".tmp");
    let tmp = path.with_file_name(tmp_name);
    let result = (|| {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    Ok(result?)
}
