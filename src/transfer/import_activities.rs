//! Import of archived activities into the activities folder.

use std::path::Path;

use crate::error::AppError;
use crate::storage::{NewImage, activity_folder_path, save_activity};
use crate::transfer::{ArchivedActivity, ConflictPolicy, ImportReport};

/// Saves the `archived` activities in `activities_directory`.
///
/// An activity whose name is already used is overwritten or skipped
/// according to `policy`. Its local image comes along when the archive
/// contains one.
///
/// # Errors
///
/// Returns the first storage error; the activities imported before it are
/// kept.
pub fn import_activities(
    activities_directory: &Path,
    archived: &[ArchivedActivity],
    policy: ConflictPolicy,
) -> Result<ImportReport, AppError> {
    let mut report = ImportReport::default();

    for item in archived {
        let target = activity_folder_path(activities_directory, &item.activity.name);
        let exists = target.is_dir();
        if exists && policy == ConflictPolicy::KeepExisting {
            report.skipped += 1;
            continue;
        }

        let mut activity = item.activity.clone();
        if item.image.is_none() {
            activity.local_image = None;
        }
        let image = item.image.as_ref().map(|image| NewImage::Bytes {
            extension: &image.extension,
            content: &image.content,
        });

        let stored = save_activity(
            activities_directory,
            activity,
            exists.then_some(target.as_path()),
            image,
        )?;
        if exists {
            report.replaced.push(stored);
        } else {
            report.added += 1;
        }
    }
    Ok(report)
}
