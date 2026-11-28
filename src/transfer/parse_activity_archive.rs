//! Reading of the activities stored in an export archive.

use std::collections::BTreeMap;
use std::io::Cursor;

use crate::activity::{Activity, validate_activity};
use crate::constants::{
    ARCHIVE_FORMAT_VERSION, MAX_ARCHIVE_ENTRIES, MAX_ARCHIVE_TEXT_FILE_BYTES, MAX_IMAGE_SIZE_BYTES,
};
use crate::error::AppError;
use crate::transfer::{
    ArchiveEntry, ArchiveManifest, ArchivedActivity, ArchivedImage, classify_archive_entry,
    read_archive_entry,
};

/// Reads every activity stored in the export archive `content`.
///
/// The whole archive is checked before anything is returned: a missing or
/// newer manifest, an unreadable activity or an invalid one makes the import
/// fail, so a damaged file is never half-imported. Images without an
/// `activity.toml` next to them are ignored.
///
/// # Errors
///
/// Returns [`AppError::InvalidArchive`], [`AppError::UnsupportedArchiveVersion`],
/// [`AppError::ArchiveTooLarge`] or [`AppError::ArchivedActivityInvalid`].
pub fn parse_activity_archive(content: &[u8]) -> Result<Vec<ArchivedActivity>, AppError> {
    let invalid = |detail: String| AppError::InvalidArchive(detail);
    let mut archive =
        zip::ZipArchive::new(Cursor::new(content)).map_err(|error| invalid(error.to_string()))?;
    if archive.len() > MAX_ARCHIVE_ENTRIES {
        return Err(invalid(format!("more than {MAX_ARCHIVE_ENTRIES} files")));
    }

    let mut manifest: Option<ArchiveManifest> = None;
    let mut activities: BTreeMap<String, Activity> = BTreeMap::new();
    let mut images: BTreeMap<String, ArchivedImage> = BTreeMap::new();

    for index in 0..archive.len() {
        let entry = archive
            .by_index(index)
            .map_err(|error| invalid(error.to_string()))?;
        let Some(kind) = entry
            .enclosed_name()
            .and_then(|path| classify_archive_entry(&path))
        else {
            continue;
        };
        match kind {
            ArchiveEntry::Manifest => {
                let text = read_archive_entry(entry, MAX_ARCHIVE_TEXT_FILE_BYTES)?;
                let text = String::from_utf8(text).map_err(|error| invalid(error.to_string()))?;
                manifest = Some(toml::from_str(&text).map_err(|error| invalid(error.to_string()))?);
            }
            ArchiveEntry::ActivityFile { folder } => {
                let text = read_archive_entry(entry, MAX_ARCHIVE_TEXT_FILE_BYTES)?;
                let text = String::from_utf8(text).map_err(|error| invalid(error.to_string()))?;
                let activity: Activity =
                    toml::from_str(&text).map_err(|error| invalid(format!("{folder}: {error}")))?;
                activities.insert(folder, activity);
            }
            ArchiveEntry::Image { folder, extension } => {
                let content = read_archive_entry(entry, MAX_IMAGE_SIZE_BYTES)?;
                images.insert(folder, ArchivedImage { extension, content });
            }
        }
    }

    let manifest = manifest.ok_or_else(|| invalid("manifest.toml is missing".to_owned()))?;
    if manifest.format > ARCHIVE_FORMAT_VERSION {
        return Err(AppError::UnsupportedArchiveVersion {
            found: manifest.format,
            supported: ARCHIVE_FORMAT_VERSION,
        });
    }

    activities
        .into_iter()
        .map(|(folder, activity)| {
            validate_activity(&activity).map_err(|source| AppError::ArchivedActivityInvalid {
                name: activity.name.clone(),
                source,
            })?;
            let image = images.remove(&folder);
            Ok(ArchivedActivity { activity, image })
        })
        .collect()
}
