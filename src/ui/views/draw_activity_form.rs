//! Drawing of the fields of the activity editor, grouped in sections.

use eframe::egui;

use crate::i18n::Translations;
use crate::ui::UiAction;
use crate::ui::state::ActivityDraft;
use crate::ui::theme::SECTION_GAP;
use crate::ui::views::{draw_identity_section, draw_image_section, draw_text_section};

/// Draws the "Identity", "Text lines" and "Image" sections of the form,
/// editing `draft` in place.
///
/// Returns [`UiAction::PickImage`] when the user wants to choose an image.
pub fn draw_activity_form(
    ui: &mut egui::Ui,
    draft: &mut ActivityDraft,
    texts: &Translations,
) -> Option<UiAction> {
    draw_identity_section(ui, draft, texts);
    ui.add_space(SECTION_GAP);
    draw_text_section(ui, draft, texts);
    ui.add_space(SECTION_GAP);
    draw_image_section(ui, draft, texts)
}
