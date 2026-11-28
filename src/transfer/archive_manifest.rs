//! Definition of [`ArchiveManifest`], the description of an export.

use serde::{Deserialize, Serialize};

/// Content of `manifest.toml` at the root of an export archive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveManifest {
    /// Version of the archive layout, increased on incompatible changes.
    pub format: u32,
    /// Name of the application that wrote the archive.
    pub application: String,
    /// Version of the application that wrote the archive.
    pub version: String,
}
