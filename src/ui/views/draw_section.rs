//! Drawing of a titled card grouping related fields.

use eframe::egui::{self, RichText, TextStyle};

use crate::ui::theme::SUBHEADING_TEXT_STYLE;
use crate::ui::views::card_frame;

/// Draws a card with a `title`, a short `description` and the `content`
/// drawn by the caller, and returns what `content` returned.
pub fn draw_section<R>(
    ui: &mut egui::Ui,
    title: &str,
    description: &str,
    content: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    card_frame(ui.style())
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(title).text_style(TextStyle::Name(SUBHEADING_TEXT_STYLE.into())),
            );
            ui.weak(description);
            ui.add_space(8.0);
            content(ui)
        })
        .inner
}
