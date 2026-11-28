//! Deletion request from the menu of an activity.

use std::path::Path;

use crate::ui::actions::select_activity;
use crate::ui::state::{Dialog, PresenceApp};

/// Opens the activity stored in `folder` and asks for confirmation before
/// deleting it.
pub fn request_delete_activity(app: &mut PresenceApp, folder: &Path) {
    select_activity(app, folder);
    if app.draft.is_some() {
        app.dialog = Some(Dialog::DeleteConfirmation);
    }
}
