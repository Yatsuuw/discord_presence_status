//! Display of a saved activity from the tray menu.

use std::path::Path;

use crate::i18n::translations_for;
use crate::presence::current_unix_millis;
use crate::storage::find_activity;
use crate::ui::actions::{display_activity, reload_activities, show_error};
use crate::ui::state::PresenceApp;

/// Displays the saved activity stored in `folder` on Discord, without
/// opening it in the editor. Discord's timer starts now.
///
/// If the activity no longer exists (deleted by hand), the list is reloaded
/// and the user is told.
pub fn start_activity(app: &mut PresenceApp, folder: &Path) {
    if let Some(stored) = find_activity(&app.activities, folder).cloned() {
        display_activity(app, stored, current_unix_millis());
    } else {
        reload_activities(app);
        show_error(app, translations_for(app.language).notice_activity_missing);
    }
}
