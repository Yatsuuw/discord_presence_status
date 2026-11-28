//! Drawing of the "Image" section of the editor.

use eframe::egui::{self, RichText};

use crate::constants::{MAX_IMAGE_REFERENCE_LENGTH, MAX_PRESENCE_TEXT_LENGTH};
use crate::i18n::Translations;
use crate::ui::UiAction;
use crate::ui::state::ActivityDraft;
use crate::ui::views::{TextFieldSpec, draw_image_picker, draw_section, draw_text_fields};

/// Draws the Discord image, its tooltip and the local image.
///
/// Returns [`UiAction::PickImage`] when the user wants to choose an image.
pub fn draw_image_section(
    ui: &mut egui::Ui,
    draft: &mut ActivityDraft,
    texts: &Translations,
) -> Option<UiAction> {
    draw_section(
        ui,
        texts.section_image_title,
        texts.section_image_description,
        |ui| {
            draw_text_fields(
                ui,
                &mut [
                    TextFieldSpec {
                        label: texts.field_large_image,
                        value: &mut draft.large_image,
                        hint: texts.hint_large_image,
                        help: texts.help_large_image,
                        max_characters: MAX_IMAGE_REFERENCE_LENGTH,
                    },
                    TextFieldSpec {
                        label: texts.field_large_text,
                        value: &mut draft.large_text,
                        hint: texts.hint_large_text,
                        help: texts.help_large_text,
                        max_characters: MAX_PRESENCE_TEXT_LENGTH,
                    },
                ],
            );
            ui.label(RichText::new(texts.field_local_image).strong());
            let action = draw_image_picker(ui, draft, texts);
            ui.label(RichText::new(texts.help_local_image).small().weak());
            action
        },
    )
}
