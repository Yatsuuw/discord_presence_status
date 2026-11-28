//! Drawing of a modal dialog with the shared look and behaviour.

use eframe::egui::{self, Id, Modal, RichText, TextStyle};

use crate::ui::UiAction;
use crate::ui::views::card_frame;

/// Width of dialogs, in logical pixels.
const DIALOG_WIDTH: f32 = 420.0;

/// Draws a modal dialog titled `title` whose content is drawn by `body`,
/// and returns the action chosen in it.
///
/// Pressing Escape or clicking outside closes the dialog
/// ([`UiAction::CloseDialog`]).
#[must_use]
pub fn draw_modal(
    context: &egui::Context,
    id: &str,
    title: &str,
    body: impl FnOnce(&mut egui::Ui) -> Option<UiAction>,
) -> Option<UiAction> {
    let frame = card_frame(&context.style_of(context.theme()));
    let modal = Modal::new(Id::unique(id)).frame(frame).show(context, |ui| {
        ui.set_width(DIALOG_WIDTH);
        ui.label(RichText::new(title).text_style(TextStyle::Heading));
        ui.add_space(8.0);
        body(ui)
    });
    match modal.inner {
        None if modal.should_close() => Some(UiAction::CloseDialog),
        action => action,
    }
}
