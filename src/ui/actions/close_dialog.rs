//! Closing of the open dialog.

use crate::ui::state::PresenceApp;

/// Closes the open dialog without doing anything, and forgets an import
/// that was waiting for a decision.
pub fn close_dialog(app: &mut PresenceApp) {
    app.dialog = None;
    app.pending_import = None;
}
