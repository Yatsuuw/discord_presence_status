//! Drawing of the "Text lines" section of the editor.

use eframe::egui;

use crate::constants::MAX_PRESENCE_TEXT_LENGTH;
use crate::i18n::Translations;
use crate::ui::state::ActivityDraft;
use crate::ui::views::{TextFieldSpec, draw_section, draw_text_fields};

/// Draws the description and the second line.
pub fn draw_text_section(ui: &mut egui::Ui, draft: &mut ActivityDraft, texts: &Translations) {
    draw_section(
        ui,
        texts.section_text_title,
        texts.section_text_description,
        |ui| {
            draw_text_fields(
                ui,
                &mut [
                    TextFieldSpec {
                        label: texts.field_details,
                        value: &mut draft.details,
                        hint: texts.hint_details,
                        help: texts.help_details,
                        max_characters: MAX_PRESENCE_TEXT_LENGTH,
                    },
                    TextFieldSpec {
                        label: texts.field_state,
                        value: &mut draft.state,
                        hint: texts.hint_state,
                        help: texts.help_state,
                        max_characters: MAX_PRESENCE_TEXT_LENGTH,
                    },
                ],
            );
        },
    );
}
