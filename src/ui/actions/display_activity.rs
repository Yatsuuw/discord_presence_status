//! Display of a saved activity on Discord.

use crate::i18n::Translations;
use crate::presence::{PresenceCommand, PresenceRequest};
use crate::storage::StoredActivity;
use crate::ui::actions::{send_presence_command, show_activity_notice};
use crate::ui::state::{ActivePresence, PresenceApp};

/// Asks Discord to display `stored`, with its timer started at
/// `started_at_millis` (now for a new start, earlier when resuming).
pub fn display_activity(app: &mut PresenceApp, stored: StoredActivity, started_at_millis: i64) {
    let request = PresenceRequest {
        activity: stored.activity.clone(),
        started_at_millis,
    };
    if !send_presence_command(app, PresenceCommand::Show(request)) {
        return;
    }

    app.active = Some(ActivePresence {
        folder: stored.folder,
        started_at_millis,
    });
    show_activity_notice(
        app,
        |texts: &Translations| texts.notice_sent,
        &stored.activity.name,
    );
}
