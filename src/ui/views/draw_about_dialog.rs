//! Drawing of the "About" dialog (version, copyright and license).

use eframe::egui::{self, RichText};

use crate::constants::{APP_DISPLAY_NAME, COPYRIGHT_NOTICE, REPOSITORY_URL};
use crate::i18n::{Translations, fill_placeholders};
use crate::ui::UiAction;
use crate::ui::views::{ButtonKind, draw_modal, styled_button};

/// Draws a modal with the application version, the copyright notice and a
/// summary of the license. Returns [`UiAction::CloseDialog`] once closed.
#[must_use]
pub fn draw_about_dialog(context: &egui::Context, texts: &Translations) -> Option<UiAction> {
    draw_modal(context, "about_dialog", APP_DISPLAY_NAME, |ui| {
        ui.weak(fill_placeholders(
            texts.about_version,
            &[("version", env!("CARGO_PKG_VERSION"))],
        ));
        ui.add_space(8.0);
        ui.label(RichText::new(format!("{COPYRIGHT_NOTICE}. {}", texts.about_rights)).strong());
        ui.label(texts.about_license);
        ui.hyperlink_to(texts.about_repository_link, REPOSITORY_URL);
        ui.small(texts.about_discord_notice);
        ui.add_space(16.0);
        ui.add(styled_button(texts.close_button, ButtonKind::Secondary))
            .clicked()
            .then_some(UiAction::CloseDialog)
    })
}
