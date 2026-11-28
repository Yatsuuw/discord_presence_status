//! Drawing of the "Identity" section of the editor.

use eframe::egui::{self, ComboBox};

use crate::activity::ActivityKind;
use crate::constants::MAX_PRESENCE_TEXT_LENGTH;
use crate::i18n::{Translations, activity_kind_label};
use crate::ui::state::ActivityDraft;
use crate::ui::views::{TextFieldSpec, draw_field, draw_section, draw_text_fields};

/// Longest Discord application ID, in digits.
const MAX_APPLICATION_ID_LENGTH: usize = 20;

/// Draws the name, the Discord application ID and the activity type.
pub fn draw_identity_section(ui: &mut egui::Ui, draft: &mut ActivityDraft, texts: &Translations) {
    draw_section(
        ui,
        texts.section_identity_title,
        texts.section_identity_description,
        |ui| {
            draw_text_fields(
                ui,
                &mut [
                    TextFieldSpec {
                        label: texts.field_name,
                        value: &mut draft.name,
                        hint: texts.hint_name,
                        help: texts.help_name,
                        max_characters: MAX_PRESENCE_TEXT_LENGTH,
                    },
                    TextFieldSpec {
                        label: texts.field_application_id,
                        value: &mut draft.application_id,
                        hint: texts.hint_application_id,
                        help: texts.help_application_id,
                        max_characters: MAX_APPLICATION_ID_LENGTH,
                    },
                ],
            );
            draw_field(ui, texts.field_kind, texts.help_kind, |ui| {
                ComboBox::from_id_salt("activity_kind")
                    .width(ui.available_width())
                    .selected_text(activity_kind_label(draft.kind, texts))
                    .show_ui(ui, |ui| {
                        for kind in ActivityKind::ALL {
                            ui.selectable_value(
                                &mut draft.kind,
                                kind,
                                activity_kind_label(kind, texts),
                            );
                        }
                    })
                    .response
            });
        },
    );
}
