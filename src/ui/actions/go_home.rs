//! Return to the home screen.

use crate::ui::state::PresenceApp;

/// Closes the editor and shows the home screen again.
///
/// Unsaved changes of the edited activity are discarded, as when another
/// activity is opened.
pub fn go_home(app: &mut PresenceApp) {
    app.draft = None;
    app.dialog = None;
}
