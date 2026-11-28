//! Storage of the local image of an activity.

use std::path::Path;

use crate::constants::{ACTIVITY_IMAGE_STEM, SUPPORTED_IMAGE_EXTENSIONS};
use crate::error::{AppError, io_error_at};
use crate::storage::{
    NewImage, check_image_size, remove_activity_images, supported_image_extension,
    write_file_atomically,
};

/// Stores `image` in `folder` as `image.<extension>` and returns that name.
///
/// The new image is written safely before the previous one (possibly in
/// another format) is removed, so a failure never loses the old image.
///
/// # Errors
///
/// * [`AppError::UnsupportedImageFormat`] for an unsupported format;
/// * [`AppError::ImageTooLarge`] when the image exceeds the size limit;
/// * [`AppError::Io`] when reading or writing fails.
pub fn store_activity_image(folder: &Path, image: NewImage<'_>) -> Result<String, AppError> {
    let unsupported = || AppError::UnsupportedImageFormat(SUPPORTED_IMAGE_EXTENSIONS.join(", "));

    let (extension, content) = match image {
        NewImage::File(source) => {
            let extension = source
                .extension()
                .and_then(|extension| supported_image_extension(&extension.to_string_lossy()))
                .ok_or_else(unsupported)?;
            let size = std::fs::metadata(source)
                .map_err(io_error_at(source))?
                .len();
            check_image_size(size)?;
            let content = std::fs::read(source).map_err(io_error_at(source))?;
            (extension, std::borrow::Cow::Owned(content))
        }
        NewImage::Bytes { extension, content } => {
            let extension = supported_image_extension(extension).ok_or_else(unsupported)?;
            check_image_size(u64::try_from(content.len()).unwrap_or(u64::MAX))?;
            (extension, std::borrow::Cow::Borrowed(content))
        }
    };

    let file_name = format!("{ACTIVITY_IMAGE_STEM}.{extension}");
    write_file_atomically(&folder.join(&file_name), &content)?;
    remove_activity_images(folder, Some(&file_name))?;
    Ok(file_name)
}
