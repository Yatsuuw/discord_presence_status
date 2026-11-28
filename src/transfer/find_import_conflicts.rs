//! Detection of imported activities whose name is already used.

use std::path::Path;

use crate::storage::activity_folder_path;
use crate::transfer::ArchivedActivity;

/// Returns the names of the `archived` activities that would overwrite an
/// existing activity of `activities_directory`.
#[must_use]
pub fn find_import_conflicts(
    activities_directory: &Path,
    archived: &[ArchivedActivity],
) -> Vec<String> {
    archived
        .iter()
        .filter(|item| activity_folder_path(activities_directory, &item.activity.name).is_dir())
        .map(|item| item.activity.name.clone())
        .collect()
}
