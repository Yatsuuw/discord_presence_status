//! Recognition of the supported image formats.

use crate::constants::SUPPORTED_IMAGE_EXTENSIONS;

/// Returns the lower-case form of `extension` when it is a supported image
/// format, `None` otherwise.
///
/// ```
/// use discord_presence_status::storage::supported_image_extension;
///
/// assert_eq!(supported_image_extension("PNG"), Some("png".to_owned()));
/// assert_eq!(supported_image_extension("txt"), None);
/// ```
#[must_use]
pub fn supported_image_extension(extension: &str) -> Option<String> {
    let extension = extension.to_lowercase();
    SUPPORTED_IMAGE_EXTENSIONS
        .contains(&extension.as_str())
        .then_some(extension)
}
