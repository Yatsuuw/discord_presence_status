//! Definition of [`ArchivedImage`], a local image read from an archive.

/// A local activity image read from an export archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchivedImage {
    /// File extension telling the image format, in lower case.
    pub extension: String,
    /// The image file content.
    pub content: Vec<u8>,
}
