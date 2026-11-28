//! Behaviour of the controls under the mouse.

use eframe::egui::Style;

/// Makes text non-selectable, as in native applications: clicking a card or
/// a label never starts a text selection, and the cursor stays an arrow.
/// Text fields remain editable and selectable.
pub fn configure_interaction(style: &mut Style) {
    style.interaction.selectable_labels = false;
}
