//! Release of the worker's Discord connection.

use crate::presence::{WorkerState, close_discord_connection};

/// Clears the activity and closes the Discord connection of `state`, if one
/// is open.
pub fn release_discord_connection(state: &mut WorkerState) {
    if let Some(connection) = state.connection.take() {
        close_discord_connection(connection);
    }
}
