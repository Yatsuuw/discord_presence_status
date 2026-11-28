//! Size limit of the local images.

use crate::constants::MAX_IMAGE_SIZE_BYTES;
use crate::error::AppError;

/// Number of bytes in a megabyte, used for error messages.
const BYTES_PER_MEGABYTE: u64 = 1024 * 1024;

/// Checks that an image of `size` bytes is within the accepted limit.
///
/// # Errors
///
/// Returns [`AppError::ImageTooLarge`] when the image is too big.
pub fn check_image_size(size: u64) -> Result<(), AppError> {
    if size > MAX_IMAGE_SIZE_BYTES {
        Err(AppError::ImageTooLarge {
            max_megabytes: MAX_IMAGE_SIZE_BYTES / BYTES_PER_MEGABYTE,
        })
    } else {
        Ok(())
    }
}
