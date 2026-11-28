//! Drawing of the header (identity, language and presence status).

use eframe::egui::{self, Align, Image, Layout, RichText, TextStyle, vec2};

use crate::constants::APP_DISPLAY_NAME;
use crate::i18n::{Language, Translations, describe_presence_error};
use crate::presence::PresenceStatus;
use crate::ui::UiAction;
use crate::ui::views::{
    ButtonKind, action_button, describe_status, draw_badge, draw_language_selector, styled_button,
};
use crate::ui::window_icon_png;

/// Size of the application logo, in logical pixels.
const LOGO_SIZE: f32 = 36.0;

/// Draws the application logo and name, the "Home" button, the language
/// selector and the presence status, and returns the action triggered.
pub fn draw_header(
    ui: &mut egui::Ui,
    status: &PresenceStatus,
    language: Language,
    texts: &Translations,
) -> Option<UiAction> {
    let display = describe_status(status, texts);
    let mut action = None;

    ui.horizontal(|ui| {
        let logo = Image::from_bytes("bytes://app_logo.png", window_icon_png());
        ui.add(logo.fit_to_exact_size(vec2(LOGO_SIZE, LOGO_SIZE)));
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(RichText::new(APP_DISPLAY_NAME).text_style(TextStyle::Heading));
            ui.weak(texts.app_tagline);
        });
        ui.add_space(12.0);
        let home = styled_button(texts.home_button, ButtonKind::Secondary);
        action = action_button(ui, home, texts.home_help, UiAction::GoHome);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            action = action
                .take()
                .or(draw_language_selector(ui, language, texts));
            ui.add_space(8.0);
            let badge = draw_badge(ui, &display.text, display.color);
            if let Some(detail) = &display.detail {
                badge.on_hover_text(detail);
            }
        });
    });
    if let PresenceStatus::Waiting { error, .. } | PresenceStatus::Rejected { error, .. } = status {
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            ui.small(describe_presence_error(error, texts));
        });
    }
    action
}
