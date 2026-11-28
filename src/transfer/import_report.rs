//! Definition of [`ImportReport`], the outcome of an import.

use crate::storage::StoredActivity;

/// What an import changed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportReport {
    /// Number of activities added.
    pub added: usize,
    /// Existing activities overwritten by imported ones.
    pub replaced: Vec<StoredActivity>,
    /// Number of imported activities skipped because their name was taken.
    pub skipped: usize,
}
