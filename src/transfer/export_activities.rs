//! Export of the activity list to a file.

use std::path::Path;

use crate::error::AppError;
use crate::storage::{StoredActivity, write_file_atomically};
use crate::transfer::build_activity_archive;

/// Writes the export archive of `activities` to `destination` and returns
/// the number of exported activities.
///
/// # Errors
///
/// Returns the errors of [`build_activity_archive`] and
/// [`write_file_atomically`].
pub fn export_activities(
    activities: &[StoredActivity],
    destination: &Path,
) -> Result<usize, AppError> {
    let content = build_activity_archive(activities)?;
    write_file_atomically(destination, &content)?;
    Ok(activities.len())
}
