//! Location of the folder of an activity.

use std::path::{Path, PathBuf};

use crate::activity::sanitize_folder_name;

/// Returns the folder an activity named `name` is stored in.
///
/// ```
/// use std::path::Path;
/// use discord_presence_status::storage::activity_folder_path;
///
/// let folder = activity_folder_path(Path::new("user_activity"), " Rust: coding ");
/// assert_eq!(folder, Path::new("user_activity").join("Rust_ coding"));
/// ```
#[must_use]
pub fn activity_folder_path(activities_directory: &Path, name: &str) -> PathBuf {
    activities_directory.join(sanitize_folder_name(name.trim()))
}
