//! Export and import of the activity list.
//!
//! An export is a standard ZIP archive, readable with any archive tool:
//!
//! ```text
//! discord-presence-activities.zip
//! ├── manifest.toml            ← format version and application version
//! └── activities/
//!     ├── Rust programming/
//!     │   ├── activity.toml
//!     │   └── image.png
//!     └── Watching anime/
//!         └── activity.toml
//! ```
//!
//! Imported archives are treated as untrusted: paths escaping their folder
//! are ignored, sizes and entry counts are limited, unknown format versions
//! are refused, and every activity is validated before anything is written.

mod archive_entry;
mod archive_manifest;
mod archived_activity;
mod archived_image;
mod build_activity_archive;
mod classify_archive_entry;
mod conflict_policy;
mod export_activities;
mod find_import_conflicts;
mod import_activities;
mod import_report;
mod parse_activity_archive;
mod read_activity_archive;
mod read_archive_entry;

pub use archive_entry::ArchiveEntry;
pub use archive_manifest::ArchiveManifest;
pub use archived_activity::ArchivedActivity;
pub use archived_image::ArchivedImage;
pub use build_activity_archive::build_activity_archive;
pub use classify_archive_entry::classify_archive_entry;
pub use conflict_policy::ConflictPolicy;
pub use export_activities::export_activities;
pub use find_import_conflicts::find_import_conflicts;
pub use import_activities::import_activities;
pub use import_report::ImportReport;
pub use parse_activity_archive::parse_activity_archive;
pub use read_activity_archive::read_activity_archive;
pub use read_archive_entry::read_archive_entry;
