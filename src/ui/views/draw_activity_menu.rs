//! Drawing of the menu opened by a right click on an activity.

use std::path::Path;

use eframe::egui;

use crate::i18n::Translations;
use crate::ui::UiAction;

/// Draws the "Start", "Stop" and "Delete" entries for the activity stored in
/// `folder` and returns the chosen one. Only the entry matching the current
/// state (displayed or not) is enabled among Start and Stop.
pub fn draw_activity_menu(
    ui: &mut egui::Ui,
    folder: &Path,
    is_active: bool,
    texts: &Translations,
) -> Option<UiAction> {
    let entries = [
        (
            texts.start_button,
            !is_active,
            UiAction::StartActivity(folder.to_path_buf()),
        ),
        (texts.stop_button, is_active, UiAction::StopPresence),
        (
            texts.delete_activity_button,
            true,
            UiAction::RequestDeleteActivity(folder.to_path_buf()),
        ),
    ];
    let mut chosen = None;
    for (label, enabled, action) in entries {
        if ui.add_enabled(enabled, egui::Button::new(label)).clicked() {
            chosen = Some(action);
            ui.close();
        }
    }
    chosen
}
