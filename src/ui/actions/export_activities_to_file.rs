//! Export of the activity list to a file chosen by the user.

use crate::constants::{ARCHIVE_DEFAULT_FILE_NAME, ARCHIVE_EXTENSION};
use crate::i18n::{fill_placeholders, translations_for};
use crate::transfer::export_activities;
use crate::ui::actions::{file_dialog, report_error, show_success};
use crate::ui::state::PresenceApp;

/// Asks where to save the export, then writes every activity and its image
/// into that ZIP file.
pub fn export_activities_to_file(app: &mut PresenceApp) {
    let texts = translations_for(app.language);
    let Some(destination) = file_dialog(
        texts.export_dialog_title,
        texts.archive_filter_name,
        &[ARCHIVE_EXTENSION],
    )
    .set_file_name(ARCHIVE_DEFAULT_FILE_NAME)
    .save_file() else {
        return;
    };

    match export_activities(&app.activities, &destination) {
        Ok(count) => {
            let file = destination
                .file_name()
                .unwrap_or_default()
                .to_string_lossy();
            let text = fill_placeholders(
                texts.notice_exported,
                &[("count", &count.to_string()), ("file", &file)],
            );
            show_success(app, text);
        }
        Err(error) => report_error(app, &error),
    }
}
