//! Loading of the window icon embedded in the executable.

use eframe::egui::IconData;

use crate::ui::window_icon_png;

/// Decodes the embedded application icon.
///
/// Returns `None` if decoding fails, in which case the window simply keeps
/// the default icon: a missing icon is not worth refusing to start.
#[must_use]
pub fn load_window_icon() -> Option<IconData> {
    eframe::icon_data::from_png_bytes(window_icon_png()).ok()
}
