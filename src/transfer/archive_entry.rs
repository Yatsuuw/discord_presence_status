//! Definition of [`ArchiveEntry`], the meaningful files of an archive.

/// A file of an export archive that the import understands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArchiveEntry {
    /// `manifest.toml`.
    Manifest,
    /// `activities/<folder>/activity.toml`.
    ActivityFile {
        /// Name of the activity folder inside the archive.
        folder: String,
    },
    /// `activities/<folder>/image.<extension>`.
    Image {
        /// Name of the activity folder inside the archive.
        folder: String,
        /// Supported image extension, in lower case.
        extension: String,
    },
}
