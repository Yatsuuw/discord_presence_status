//! Drawing of the small picture representing an activity.

use std::path::Path;

use eframe::egui::{self, Align2, CornerRadius, FontId, Image, Sense, vec2};

use crate::ui::theme::{ACCENT_COLOR, ACCENT_TEXT_COLOR, CONTROL_RADIUS};
use crate::ui::views::local_image_uri;

/// Share of the square taken by the initial letter.
const INITIAL_SCALE: f32 = 0.45;

/// Draws a square of `size` pixels showing the local `image` of an activity,
/// or the first letter of its `name` on the accent color when it has none.
pub fn draw_activity_avatar(ui: &mut egui::Ui, image: Option<&Path>, name: &str, size: f32) {
    let corner_radius = CornerRadius::same(CONTROL_RADIUS);
    if let Some(path) = image {
        ui.add(
            Image::new(local_image_uri(path))
                .fit_to_exact_size(vec2(size, size))
                .corner_radius(corner_radius),
        );
        return;
    }
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let initial: String = name
        .trim()
        .chars()
        .next()
        .map_or_else(|| "?".to_owned(), |letter| letter.to_uppercase().collect());
    let painter = ui.painter();
    painter.rect_filled(rect, corner_radius, ACCENT_COLOR);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        initial,
        FontId::proportional(size * INITIAL_SCALE),
        ACCENT_TEXT_COLOR,
    );
}
