//! Reading of an export archive from disk.

use std::path::Path;

use crate::constants::MAX_ARCHIVE_SIZE_BYTES;
use crate::error::{AppError, io_error_at};
use crate::transfer::{ArchivedActivity, parse_activity_archive, read_archive_entry};

/// Reads the activities of the export archive stored at `path`.
///
/// # Errors
///
/// Returns [`AppError::Io`] when the file cannot be read, or any error of
/// [`parse_activity_archive`].
pub fn read_activity_archive(path: &Path) -> Result<Vec<ArchivedActivity>, AppError> {
    let file = std::fs::File::open(path).map_err(io_error_at(path))?;
    let content = read_archive_entry(file, MAX_ARCHIVE_SIZE_BYTES)?;
    parse_activity_archive(&content)
}
