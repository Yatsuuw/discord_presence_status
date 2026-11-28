//! Removal of the local images of an activity.

use std::path::Path;

use crate::constants::{ACTIVITY_IMAGE_STEM, SUPPORTED_IMAGE_EXTENSIONS};
use crate::error::{AppError, io_error_at};

/// Deletes every `image.<extension>` file found in `folder`, except the one
/// named `keep` (if any).
///
/// Only files the application itself creates are touched; anything else the
/// user put in the folder is left alone.
///
/// # Errors
///
/// Returns [`AppError::Io`] when an existing image cannot be deleted.
pub fn remove_activity_images(folder: &Path, keep: Option<&str>) -> Result<(), AppError> {
    for extension in SUPPORTED_IMAGE_EXTENSIONS {
        let file_name = format!("{ACTIVITY_IMAGE_STEM}.{extension}");
        let path = folder.join(&file_name);
        if keep != Some(file_name.as_str()) && path.is_file() {
            std::fs::remove_file(&path).map_err(io_error_at(&path))?;
        }
    }
    Ok(())
}
