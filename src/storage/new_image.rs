//! Definition of [`NewImage`], a local image to store with an activity.

use std::path::Path;

/// Where the new local image of an activity comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewImage<'source> {
    /// A file chosen by the user.
    File(&'source Path),
    /// Image data already in memory (for example from an imported archive).
    Bytes {
        /// File extension telling the image format, such as `png`.
        extension: &'source str,
        /// The image file content.
        content: &'source [u8],
    },
}
