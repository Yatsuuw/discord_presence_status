//! Drawing of a small rounded badge with a colored dot.

use eframe::egui::{self, Color32, CornerRadius, Frame, Margin, Response};

use crate::ui::theme::CONTROL_RADIUS;
use crate::ui::views::draw_status_dot;

/// Opacity of the badge background tint.
const TINT_OPACITY: f32 = 0.18;

/// Draws `text` in a rounded badge tinted with `color`, with a dot of that
/// color, the dot always shown first. The text keeps the main
/// text color, so it stays readable in both modes whatever the color.
pub fn draw_badge(ui: &mut egui::Ui, text: &str, color: Color32) -> Response {
    Frame::new()
        .fill(color.gamma_multiply(TINT_OPACITY))
        .corner_radius(CornerRadius::same(CONTROL_RADIUS))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            // In a right-to-left area the items are placed from the right:
            // adding the text first keeps the dot visually first.
            let right_to_left = ui.layout().prefer_right_to_left();
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if right_to_left {
                    ui.label(text);
                    draw_status_dot(ui, color);
                } else {
                    draw_status_dot(ui, color);
                    ui.label(text);
                }
            });
        })
        .response
}
