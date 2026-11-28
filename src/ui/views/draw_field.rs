//! Drawing of one form field with its label and help text.

use eframe::egui::{self, Response, RichText};

/// Space left under a field, in logical pixels.
const FIELD_GAP: f32 = 6.0;

/// Draws a field: its `label` on top, the control added by `add_control`,
/// then the `help` text, always visible, underneath.
///
/// The label is linked to the control so screen readers announce it, and
/// the help is also shown when hovering the control.
pub fn draw_field(
    ui: &mut egui::Ui,
    label: &str,
    help: &str,
    add_control: impl FnOnce(&mut egui::Ui) -> Response,
) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        let label = ui.label(RichText::new(label).strong());
        add_control(ui).on_hover_text(help).labelled_by(label.id);
        ui.label(RichText::new(help).small().weak());
    });
    ui.add_space(FIELD_GAP);
}
