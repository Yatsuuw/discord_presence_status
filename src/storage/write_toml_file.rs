//! Writing of a TOML file with an explanatory header.

use std::path::Path;

use serde::Serialize;

use crate::error::AppError;
use crate::storage::write_file_atomically;

/// Serialises `value` as TOML and writes it to `path`, preceded by `header`
/// (comment lines explaining what the file is).
///
/// # Errors
///
/// Returns [`AppError::Serialize`] or [`AppError::Io`] on failure.
pub fn write_toml_file<T: Serialize>(path: &Path, header: &str, value: &T) -> Result<(), AppError> {
    let content = format!("{header}{}", toml::to_string_pretty(value)?);
    write_file_atomically(path, content.as_bytes())
}
