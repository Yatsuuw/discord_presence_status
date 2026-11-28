//! Writing of an `activity.toml` file.

use std::path::Path;

use crate::activity::Activity;
use crate::constants::ACTIVITY_FILE_NAME;
use crate::error::AppError;
use crate::storage::write_toml_file;

/// Comment written at the top of every activity file.
const FILE_HEADER: &str = "# Activity managed by Discord Presence Status.\n\
# You may edit this file by hand while the application is closed.\n\n";

/// Writes `activity` to `folder/activity.toml`, safely (see
/// [`write_file_atomically`](crate::storage::write_file_atomically)).
///
/// # Errors
///
/// Returns [`AppError::Serialize`] or [`AppError::Io`] on failure.
pub fn write_activity_file(folder: &Path, activity: &Activity) -> Result<(), AppError> {
    write_toml_file(&folder.join(ACTIVITY_FILE_NAME), FILE_HEADER, activity)
}
