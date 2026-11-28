//! Creation of an export archive in memory.

use std::io::{Cursor, Write};

use crate::constants::{
    ACTIVITY_FILE_NAME, APP_DISPLAY_NAME, ARCHIVE_ACTIVITIES_FOLDER, ARCHIVE_FORMAT_VERSION,
    ARCHIVE_MANIFEST_NAME,
};
use crate::error::{AppError, io_error_at};
use crate::storage::{StoredActivity, local_image_path};
use crate::transfer::ArchiveManifest;

/// Builds the export archive of `activities` and returns its bytes.
///
/// Each activity keeps its folder name; its local image is included when it
/// exists on disk.
///
/// # Errors
///
/// Returns [`AppError::Serialize`] when an activity cannot be converted, or
/// [`AppError::Io`] when an image cannot be read.
pub fn build_activity_archive(activities: &[StoredActivity]) -> Result<Vec<u8>, AppError> {
    let failure = |error: &dyn std::fmt::Display| AppError::InvalidArchive(error.to_string());
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let mut add_file = |name: String, content: &[u8]| -> Result<(), AppError> {
        archive
            .start_file(name, options)
            .map_err(|error| failure(&error))?;
        archive.write_all(content).map_err(|error| failure(&error))
    };

    let manifest = ArchiveManifest {
        format: ARCHIVE_FORMAT_VERSION,
        application: APP_DISPLAY_NAME.to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
    };
    add_file(
        ARCHIVE_MANIFEST_NAME.to_owned(),
        toml::to_string_pretty(&manifest)?.as_bytes(),
    )?;

    for stored in activities {
        let folder = stored
            .folder
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        let prefix = format!("{ARCHIVE_ACTIVITIES_FOLDER}/{folder}");
        let activity = toml::to_string_pretty(&stored.activity)?;
        add_file(
            format!("{prefix}/{ACTIVITY_FILE_NAME}"),
            activity.as_bytes(),
        )?;

        if let Some(image) = local_image_path(stored) {
            let content = std::fs::read(&image).map_err(io_error_at(&image))?;
            let name = image.file_name().unwrap_or_default().to_string_lossy();
            add_file(format!("{prefix}/{name}"), &content)?;
        }
    }

    let cursor = archive.finish().map_err(|error| failure(&error))?;
    Ok(cursor.into_inner())
}
