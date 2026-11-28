//! Drawing of the live preview of the activity as Discord shows it.

use eframe::egui::{self, CornerRadius, Frame, Margin, RichText, TextStyle};

use crate::i18n::{Translations, activity_kind_label, fill_placeholders};
use crate::ui::state::ActivityDraft;
use crate::ui::theme::{CONTROL_RADIUS, SUBHEADING_TEXT_STYLE};
use crate::ui::views::{card_frame, draw_activity_avatar};

/// Size of the picture in the preview, in logical pixels.
const IMAGE_SIZE: f32 = 80.0;

/// Draws a card previewing the edited activity, updated while typing.
///
/// `elapsed` is the Discord timer of the activity (`00:00` when it is not
/// displayed).
pub fn draw_activity_preview(
    ui: &mut egui::Ui,
    draft: &ActivityDraft,
    elapsed: &str,
    texts: &Translations,
) {
    card_frame(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let heading = TextStyle::Name(SUBHEADING_TEXT_STYLE.into());
        ui.label(RichText::new(texts.preview_title).text_style(heading));
        ui.add_space(6.0);

        Frame::new()
            .fill(ui.visuals().panel_fill)
            .corner_radius(CornerRadius::same(CONTROL_RADIUS))
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let kind = activity_kind_label(draft.kind, texts).to_uppercase();
                ui.label(RichText::new(kind).small().strong());
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    draw_activity_avatar(
                        ui,
                        draft.preview_image.as_deref(),
                        &draft.name,
                        IMAGE_SIZE,
                    );
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        let name = draft.name.trim();
                        let name = if name.is_empty() {
                            texts.preview_placeholder_name
                        } else {
                            name
                        };
                        ui.label(RichText::new(name).strong());
                        for line in [draft.details.trim(), draft.state.trim()] {
                            if !line.is_empty() {
                                ui.label(line);
                            }
                        }
                        ui.small(fill_placeholders(
                            texts.preview_elapsed,
                            &[("elapsed", elapsed)],
                        ));
                    });
                });
            });
        ui.add_space(6.0);
        ui.label(RichText::new(texts.preview_caption).small().weak());
    });
}
