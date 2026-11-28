//! Opening of an activity in the editor.

use std::path::Path;

use crate::storage::find_activity;
use crate::ui::state::{PresenceApp, draft_from_stored};

/// Opens the activity stored in `folder` in the editor.
///
/// Unsaved changes of the previously edited activity are discarded.
pub fn select_activity(app: &mut PresenceApp, folder: &Path) {
    app.dialog = None;
    app.draft = find_activity(&app.activities, folder).map(draft_from_stored);
}
