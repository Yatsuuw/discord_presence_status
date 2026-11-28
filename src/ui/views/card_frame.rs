//! The frame shared by every card of the interface.

use eframe::egui::{CornerRadius, Frame, Margin, Style};

use crate::ui::theme::{CARD_PADDING, CARD_RADIUS};

/// Returns a rounded, bordered frame with the card background of `style`
/// (the current mode). Used by cards and dialogs.
pub fn card_frame(style: &Style) -> Frame {
    let visuals = &style.visuals;
    Frame::new()
        .fill(visuals.window_fill)
        .stroke(visuals.widgets.noninteractive.bg_stroke)
        .corner_radius(CornerRadius::same(CARD_RADIUS))
        .inner_margin(Margin::same(CARD_PADDING))
}
