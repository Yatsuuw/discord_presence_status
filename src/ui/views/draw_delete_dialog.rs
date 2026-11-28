//! Drawing of the delete confirmation dialog.

use eframe::egui;

use crate::i18n::{Translations, fill_placeholders};
use crate::ui::UiAction;
use crate::ui::views::{ButtonKind, draw_modal, styled_button};

/// Draws a modal asking to confirm the deletion of the activity `name`.
///
/// Returns [`UiAction::ConfirmDelete`] or [`UiAction::CloseDialog`].
#[must_use]
pub fn draw_delete_dialog(
    context: &egui::Context,
    name: &str,
    texts: &Translations,
) -> Option<UiAction> {
    let display_name = if name.trim().is_empty() {
        texts.delete_dialog_unnamed
    } else {
        name
    };
    draw_modal(context, "delete_dialog", texts.delete_dialog_title, |ui| {
        ui.label(fill_placeholders(
            texts.delete_dialog_message,
            &[("name", display_name)],
        ));
        ui.add_space(16.0);
        let mut action = None;
        ui.horizontal(|ui| {
            let choices = [
                (
                    texts.delete_button,
                    ButtonKind::Danger,
                    UiAction::ConfirmDelete,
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
    })
}
