//! Drawing of one single-line text field of the editor form.

use eframe::egui::{self, Margin, TextEdit};

use crate::ui::views::{TextFieldSpec, draw_field};

/// Inner margin of text fields, for a comfortable click target.
const FIELD_MARGIN: Margin = Margin::symmetric(10, 7);

/// Draws the text field described by `spec`, with its label and help text
/// (see [`draw_field`]).
pub fn draw_text_field(ui: &mut egui::Ui, spec: &mut TextFieldSpec<'_>) {
    draw_field(ui, spec.label, spec.help, |ui| {
        ui.add(
            TextEdit::singleline(spec.value)
                .hint_text(spec.hint)
                .char_limit(spec.max_characters)
                .margin(FIELD_MARGIN)
                .desired_width(f32::INFINITY),
        )
    });
}
