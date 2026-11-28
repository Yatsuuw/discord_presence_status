//! Sending of a command to the presence worker.

use crate::i18n::translations_for;
use crate::presence::PresenceCommand;
use crate::ui::actions::show_error;
use crate::ui::state::PresenceApp;

/// Sends `command` to the presence worker and tells whether it was received.
///
/// If the worker stopped unexpectedly, the user is told to restart the
/// application.
pub fn send_presence_command(app: &mut PresenceApp, command: PresenceCommand) -> bool {
    let sent = app.presence.commands.send(command).is_ok();
    if !sent {
        show_error(app, translations_for(app.language).notice_worker_stopped);
    }
    sent
}
