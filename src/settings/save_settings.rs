//! Writing of the settings file.

use std::path::Path;

use crate::error::AppError;
use crate::settings::Settings;
use crate::storage::write_toml_file;

/// Comment written at the top of the settings file.
const FILE_HEADER: &str = "# Preferences of Discord Presence Status.\n\n";

/// Saves `settings` to `path`, creating its folder if needed, safely (see
/// [`write_file_atomically`](crate::storage::write_file_atomically)).
///
/// # Errors
///
/// Returns [`AppError::Serialize`] or [`AppError::Io`] on failure.
pub fn save_settings(path: &Path, settings: &Settings) -> Result<(), AppError> {
    write_toml_file(path, FILE_HEADER, settings)
}
