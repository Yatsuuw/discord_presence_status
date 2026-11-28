//! Drawing of several text fields in a row.

use eframe::egui;

use crate::ui::views::{TextFieldSpec, draw_text_field};

/// Draws every field of `fields`, top to bottom.
pub fn draw_text_fields(ui: &mut egui::Ui, fields: &mut [TextFieldSpec<'_>]) {
    for field in fields {
        draw_text_field(ui, field);
    }
}
