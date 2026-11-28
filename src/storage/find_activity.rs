//! Lookup of a loaded activity by its folder.

use std::path::Path;

use crate::storage::StoredActivity;

/// Returns the activity of `activities` stored in `folder`, if any.
#[must_use]
pub fn find_activity<'list>(
    activities: &'list [StoredActivity],
    folder: &Path,
) -> Option<&'list StoredActivity> {
    activities.iter().find(|stored| stored.folder == folder)
}
