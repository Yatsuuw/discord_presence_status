//! Import of activities from a file chosen by the user.

use crate::constants::ARCHIVE_EXTENSION;
use crate::i18n::translations_for;
use crate::transfer::{ConflictPolicy, find_import_conflicts, read_activity_archive};
use crate::ui::actions::{apply_import, file_dialog, report_error, show_error};
use crate::ui::state::{Dialog, PendingImport, PresenceApp};

/// Asks for an export file, reads and checks it, then imports it.
///
/// When some imported activities have the name of existing ones, nothing is
/// written yet: a dialog asks whether to replace them or keep the existing
/// ones.
pub fn import_activities_from_file(app: &mut PresenceApp) {
    let texts = translations_for(app.language);
    let Some(source) = file_dialog(
        texts.import_dialog_title,
        texts.archive_filter_name,
        &[ARCHIVE_EXTENSION],
    )
    .pick_file() else {
        return;
    };

    let activities = match read_activity_archive(&source) {
        Ok(activities) => activities,
        Err(error) => {
            report_error(app, &error);
            return;
        }
    };
    if activities.is_empty() {
        show_error(app, texts.notice_import_empty);
        return;
    }

    let conflicts = find_import_conflicts(&app.activities_directory, &activities);
    app.pending_import = Some(PendingImport {
        activities,
        conflicts,
    });
    if app
        .pending_import
        .as_ref()
        .is_some_and(|pending| pending.conflicts.is_empty())
    {
        apply_import(app, ConflictPolicy::KeepExisting);
    } else {
        app.dialog = Some(Dialog::ImportConflicts);
    }
}
