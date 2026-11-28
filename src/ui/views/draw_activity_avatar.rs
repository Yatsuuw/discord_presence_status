//! Drawing of the small picture representing an activity.

use eframe::egui::{
    self, Align2, CornerRadius, FontId, Image, Sense, TextureOptions, load::SizeHint,
    load::TexturePoll, vec2,
};

use crate::ui::theme::{ACCENT_COLOR, ACCENT_TEXT_COLOR, CONTROL_RADIUS};

/// Share of the square taken by the initial letter.
const INITIAL_SCALE: f32 = 0.45;

/// Draws a square of `size` pixels showing the image at `uri` (a local file
/// or a web address), or the first letter of `name` on the accent color.
///
/// The letter is also shown while the image loads and when it cannot be
/// loaded (missing file, offline…): the interface never shows a loading
/// error.
pub fn draw_activity_avatar(ui: &mut egui::Ui, uri: Option<&str>, name: &str, size: f32) {
    let corner_radius = CornerRadius::same(CONTROL_RADIUS);
    let loaded = uri.and_then(|uri| {
        let hint = SizeHint::Size {
            width: 256,
            height: 256,
            maintain_aspect_ratio: true,
        };
        match ui.ctx().try_load_texture(uri, TextureOptions::LINEAR, hint) {
            Ok(TexturePoll::Ready { texture }) => Some(texture),
            Ok(TexturePoll::Pending { .. }) | Err(_) => None,
        }
    });

    if let Some(texture) = loaded {
        ui.add(
            Image::from_texture(texture)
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
