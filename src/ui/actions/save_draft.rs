//! Saving of the activity open in the editor.

use eframe::egui;

use crate::i18n::Translations;
use crate::storage::{NewImage, StoredActivity, save_activity};
use crate::ui::actions::{
    refresh_active_presence, reload_activities, report_error, show_activity_notice,
};
use crate::ui::state::{PresenceApp, draft_from_stored, draft_to_activity};

/// Saves the activity open in the editor and returns it on success.
///
/// If that activity is currently displayed on Discord, the presence is
/// updated right away while keeping its timer running.
pub fn save_draft(app: &mut PresenceApp, context: &egui::Context) -> Option<StoredActivity> {
    let draft = app.draft.as_ref()?;
    let previous_folder = draft.folder.clone();

    let result = save_activity(
        &app.activities_directory,
        draft_to_activity(draft),
        previous_folder.as_deref(),
        draft.new_image.as_deref().map(NewImage::File),
    );

    let stored = match result {
        Ok(stored) => stored,
        Err(error) => {
            report_error(app, &error);
            return None;
        }
    };

    // The image file may have been replaced under the same name.
    context.forget_all_images();

    if let Some(previous_folder) = &previous_folder {
        refresh_active_presence(app, previous_folder, &stored);
    }
    reload_activities(app);
    app.draft = Some(draft_from_stored(&stored));
    show_activity_notice(
        app,
        |texts: &Translations| texts.notice_saved,
        &stored.activity.name,
    );
    Some(stored)
}
