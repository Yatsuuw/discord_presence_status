//! Update of the displayed activity after it changed on disk.

use std::path::Path;

use crate::presence::{PresenceCommand, PresenceRequest};
use crate::storage::StoredActivity;
use crate::ui::actions::send_presence_command;
use crate::ui::state::PresenceApp;

/// Sends `stored` to Discord again if the displayed activity was the one in
/// `previous_folder`, keeping its timer running.
///
/// Used after an activity was saved (possibly renamed) or replaced by an
/// import.
pub fn refresh_active_presence(
    app: &mut PresenceApp,
    previous_folder: &Path,
    stored: &StoredActivity,
) {
    let Some(active) = app
        .active
        .as_mut()
        .filter(|active| active.folder == previous_folder)
    else {
        return;
    };
    active.folder.clone_from(&stored.folder);
    let request = PresenceRequest {
        activity: stored.activity.clone(),
        started_at_millis: active.started_at_millis,
    };
    send_presence_command(app, PresenceCommand::Show(request));
}
