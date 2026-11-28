//! Drawing of one numbered step of the getting-started screen.

use eframe::egui::{self, Align2, FontId, Label, Sense, vec2};

use crate::ui::theme::{ACCENT_COLOR, ACCENT_TEXT_COLOR};

/// Diameter of the step number, in logical pixels.
const STEP_SIZE: f32 = 28.0;

/// Size of the step number, in points.
const NUMBER_FONT_SIZE: f32 = 14.0;

/// Draws step `number`: a round number on the accent color, then `text`.
pub fn draw_welcome_step(ui: &mut egui::Ui, number: u8, text: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(STEP_SIZE, STEP_SIZE), Sense::hover());
        let painter = ui.painter();
        painter.circle_filled(rect.center(), STEP_SIZE / 2.0, ACCENT_COLOR);
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            number.to_string(),
            FontId::proportional(NUMBER_FONT_SIZE),
            ACCENT_TEXT_COLOR,
        );
        ui.add(Label::new(text).wrap());
    });
}
