//! Import of the pending activities.

use crate::i18n::{fill_placeholders, translations_for};
use crate::transfer::{ConflictPolicy, import_activities};
use crate::ui::actions::{
    refresh_active_presence, reload_activities, report_error, select_activity, show_success,
};
use crate::ui::state::PresenceApp;

/// Saves the pending activities, handling name conflicts with `policy`,
/// then tells the user what changed.
///
/// A replaced activity that is displayed on Discord is updated right away,
/// and the editor shows the imported version of a replaced activity.
pub fn apply_import(app: &mut PresenceApp, policy: ConflictPolicy) {
    app.dialog = None;
    let Some(pending) = app.pending_import.take() else {
        return;
    };

    let result = import_activities(&app.activities_directory, &pending.activities, policy);
    reload_activities(app);
    let report = match result {
        Ok(report) => report,
        Err(error) => {
            report_error(app, &error);
            return;
        }
    };

    for stored in &report.replaced {
        refresh_active_presence(app, &stored.folder, stored);
    }
    if let Some(folder) = app.draft.as_ref().and_then(|draft| draft.folder.clone()) {
        select_activity(app, &folder);
    }

    let texts = translations_for(app.language);
    let text = fill_placeholders(
        texts.notice_imported,
        &[
            ("added", &report.added.to_string()),
            ("replaced", &report.replaced.len().to_string()),
            ("skipped", &report.skipped.to_string()),
        ],
    );
    show_success(app, text);
}
