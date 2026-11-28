//! Drawing of the local image preview and its buttons.

use eframe::egui;

use crate::i18n::Translations;
use crate::ui::UiAction;
use crate::ui::state::ActivityDraft;
use crate::ui::views::{
    ButtonKind, action_button, draw_activity_avatar, local_image_uri, styled_button,
};

/// Size of the preview, in logical pixels.
const PREVIEW_SIZE: f32 = 72.0;

/// Draws the local image preview with "Choose" and "Remove" buttons.
///
/// Removing only clears the form; the file is deleted when the activity is
/// saved. Returns [`UiAction::PickImage`] when the user wants a new image.
pub fn draw_image_picker(
    ui: &mut egui::Ui,
    draft: &mut ActivityDraft,
    texts: &Translations,
) -> Option<UiAction> {
    let mut action = None;
    ui.horizontal(|ui| {
        let image = draft.preview_image.as_deref().map(local_image_uri);
        draw_activity_avatar(ui, image.as_deref(), &draft.name, PREVIEW_SIZE);
        ui.vertical(|ui| {
            if draft.preview_image.is_none() {
                ui.weak(texts.no_image);
            }
            ui.horizontal(|ui| {
                let choose = styled_button(texts.choose_image_button, ButtonKind::Secondary);
                action = action_button(ui, choose, texts.help_local_image, UiAction::PickImage);
                let remove = styled_button(texts.remove_image_button, ButtonKind::Secondary);
                let removed = draft.preview_image.is_some()
                    && ui
                        .add(remove)
                        .on_hover_text(texts.remove_image_help)
                        .clicked();
                if removed {
                    draft.local_image = None;
                    draft.new_image = None;
                    draft.preview_image = None;
                }
            });
        });
    });
    action
}
