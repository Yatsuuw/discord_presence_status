//! Publication of the open window to the threads that wake it up.

use eframe::egui;

use crate::ui::state::RepaintTarget;

/// Makes `context` the window that the presence worker and the tray icon
/// wake up; `None` once the window is closed.
pub fn publish_repaint_context(target: &RepaintTarget, context: Option<egui::Context>) {
    if let Ok(mut current) = target.lock() {
        *current = context;
    }
}
