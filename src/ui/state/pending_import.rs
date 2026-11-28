//! Definition of [`PendingImport`], an import waiting for a decision.

use crate::transfer::ArchivedActivity;

/// Activities read from an export file, waiting for the user to decide what
/// to do with those whose name is already used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingImport {
    /// Every activity of the file, already validated.
    pub activities: Vec<ArchivedActivity>,
    /// Names of the activities that would overwrite an existing one.
    pub conflicts: Vec<String>,
}
