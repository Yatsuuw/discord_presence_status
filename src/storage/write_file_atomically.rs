//! Crash-safe writing of a file.

use std::path::Path;

use crate::error::{AppError, io_error_at};
use crate::storage::ensure_directory;

/// Writes `content` to `path`, creating its folder when needed.
///
/// The content first goes to a temporary file next to the target, which then
/// replaces it: a crash or a full disk never leaves a half-written file
/// behind, and the previous version stays intact until the new one is
/// complete.
///
/// # Errors
///
/// Returns [`AppError::Io`] when the folder or the file cannot be written.
pub fn write_file_atomically(path: &Path, content: &[u8]) -> Result<(), AppError> {
    if let Some(folder) = path.parent() {
        ensure_directory(folder)?;
    }
    let mut temporary_name = path.file_name().unwrap_or_default().to_os_string();
    temporary_name.push(".tmp");
    let temporary_path = path.with_file_name(temporary_name);

    std::fs::write(&temporary_path, content).map_err(io_error_at(&temporary_path))?;
    std::fs::rename(&temporary_path, path).map_err(io_error_at(path))
}
