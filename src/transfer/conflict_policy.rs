//! Definition of [`ConflictPolicy`].

/// What to do with an imported activity whose name is already used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictPolicy {
    /// Overwrite the existing activity with the imported one.
    Replace,
    /// Leave the existing activity unchanged and skip the imported one.
    KeepExisting,
}
