//! Resumption of the activity handed over by the previous process.

use crate::launch::PresenceHandover;
use crate::storage::find_activity;
use crate::ui::actions::display_activity;
use crate::ui::state::PresenceApp;

/// Displays again the activity described by `handover`, keeping its timer.
///
/// Does nothing if the activity no longer exists.
pub fn resume_presence(app: &mut PresenceApp, handover: &PresenceHandover) {
    if let Some(stored) = find_activity(&app.activities, &handover.folder).cloned() {
        display_activity(app, stored, handover.started_at_millis);
    }
}
