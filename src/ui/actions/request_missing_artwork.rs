//! Download of the Discord images the interface needs.

use std::sync::Arc;

use crate::artwork::request_application_assets;
use crate::ui::repaint_window;
use crate::ui::state::PresenceApp;

/// Starts downloading the image list of every application whose activities
/// use an uploaded image (an asset key rather than an address).
///
/// Called on every frame of the window: applications already known or being
/// downloaded are skipped, so nothing is requested twice. Without a window
/// (application behind the tray icon), nothing is downloaded.
pub fn request_missing_artwork(app: &PresenceApp) {
    for stored in &app.activities {
        let uses_asset_key = stored
            .activity
            .large_image
            .as_deref()
            .is_some_and(|reference| !reference.starts_with("https://"));
        if uses_asset_key {
            let target = Arc::clone(&app.repaint_target);
            request_application_assets(
                &app.artwork,
                &stored.activity.application_id,
                Arc::new(move || repaint_window(&target)),
            );
        }
    }
}
