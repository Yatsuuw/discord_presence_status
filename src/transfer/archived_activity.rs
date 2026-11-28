//! Definition of [`ArchivedActivity`], an activity read from an archive.

use crate::activity::Activity;
use crate::transfer::ArchivedImage;

/// An activity read (and validated) from an export archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchivedActivity {
    /// The activity, as described by its `activity.toml`.
    pub activity: Activity,
    /// Its local image, when the archive contains one.
    pub image: Option<ArchivedImage>,
}
