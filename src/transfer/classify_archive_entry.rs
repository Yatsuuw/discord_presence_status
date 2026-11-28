//! Recognition of the files of an export archive.

use std::path::{Component, Path};

use crate::constants::{
    ACTIVITY_FILE_NAME, ACTIVITY_IMAGE_STEM, ARCHIVE_ACTIVITIES_FOLDER, ARCHIVE_MANIFEST_NAME,
};
use crate::storage::supported_image_extension;
use crate::transfer::ArchiveEntry;

/// Tells what the archive file at `path` is, or `None` if the import ignores
/// it.
///
/// `path` must already be a safe relative path (see `ZipFile::enclosed_name`).
/// Only the exact layout written by the export is recognised; anything else
/// (other files, deeper folders) is ignored.
///
/// ```
/// use std::path::Path;
/// use discord_presence_status::transfer::{ArchiveEntry, classify_archive_entry};
///
/// let entry = classify_archive_entry(Path::new("activities/Coding/image.PNG"));
/// assert_eq!(
///     entry,
///     Some(ArchiveEntry::Image { folder: "Coding".to_owned(), extension: "png".to_owned() })
/// );
/// ```
#[must_use]
pub fn classify_archive_entry(path: &Path) -> Option<ArchiveEntry> {
    let parts: Vec<&str> = path
        .components()
        .map(|component| match component {
            Component::Normal(part) => part.to_str(),
            _ => None,
        })
        .collect::<Option<_>>()?;

    match parts.as_slice() {
        [ARCHIVE_MANIFEST_NAME] => Some(ArchiveEntry::Manifest),
        [ARCHIVE_ACTIVITIES_FOLDER, folder, ACTIVITY_FILE_NAME] => {
            Some(ArchiveEntry::ActivityFile {
                folder: (*folder).to_owned(),
            })
        }
        [ARCHIVE_ACTIVITIES_FOLDER, folder, file] => {
            let (stem, extension) = file.rsplit_once('.')?;
            let extension = supported_image_extension(extension)?;
            (stem == ACTIVITY_IMAGE_STEM).then(|| ArchiveEntry::Image {
                folder: (*folder).to_owned(),
                extension,
            })
        }
        _ => None,
    }
}
