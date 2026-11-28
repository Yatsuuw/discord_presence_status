//! A button with a tooltip that reports an action when clicked.

use eframe::egui::{self, Button};

use crate::ui::UiAction;

/// Adds `button` with the explanation `help` (shown on hover and read by
/// screen readers) and returns `action` when it is clicked.
pub fn action_button(
    ui: &mut egui::Ui,
    button: Button<'_>,
    help: &str,
    action: UiAction,
) -> Option<UiAction> {
    ui.add(button)
        .on_hover_text(help)
        .clicked()
        .then_some(action)
}
