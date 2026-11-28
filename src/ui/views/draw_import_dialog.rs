//! Drawing of the dialog about imported activities whose name is taken.

use eframe::egui;

use crate::i18n::{Translations, fill_placeholders};
use crate::transfer::ConflictPolicy;
use crate::ui::UiAction;
use crate::ui::views::{ButtonKind, draw_modal, styled_button};

/// Draws a modal listing the `conflicts` (names of imported activities that
/// already exist) and asking whether to replace them.
///
/// Returns [`UiAction::ConfirmImport`] or [`UiAction::CloseDialog`].
#[must_use]
pub fn draw_import_dialog(
    context: &egui::Context,
    conflicts: &[String],
    texts: &Translations,
) -> Option<UiAction> {
    draw_modal(
        context,
        "import_dialog",
        texts.import_conflict_title,
        |ui| {
            ui.label(fill_placeholders(
                texts.import_conflict_message,
                &[
                    ("count", &conflicts.len().to_string()),
                    ("names", &conflicts.join(", ")),
                ],
            ));
            ui.label(texts.import_conflict_question);
            ui.add_space(16.0);
            let mut action = None;
            ui.horizontal_wrapped(|ui| {
                let choices = [
                    (
                        texts.import_replace_button,
                        ButtonKind::Primary,
                        UiAction::ConfirmImport(ConflictPolicy::Replace),
                    ),
                    (
                        texts.import_keep_button,
                        ButtonKind::Secondary,
                        UiAction::ConfirmImport(ConflictPolicy::KeepExisting),
                    ),
                    (
                        texts.cancel_button,
                        ButtonKind::Secondary,
                        UiAction::CloseDialog,
                    ),
                ];
                for (label, kind, choice) in choices {
                    if ui.add(styled_button(label, kind)).clicked() {
                        action = Some(choice);
                    }
                }
            });
            action
        },
    )
}
