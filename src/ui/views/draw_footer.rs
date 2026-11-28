//! Drawing of the footer (messages, activities folder and "About").

use std::path::Path;

use eframe::egui::{self, Align, Layout};

use crate::i18n::{Translations, fill_placeholders};
use crate::ui::UiAction;
use crate::ui::state::{Notice, NoticeKind};
use crate::ui::theme::{DANGER_COLOR, SUCCESS_COLOR};
use crate::ui::views::{ButtonKind, action_button, draw_badge, styled_button};

/// Draws the last message, the button opening the activities folder and the
/// "About" button.
pub fn draw_footer(
    ui: &mut egui::Ui,
    notice: Option<&Notice>,
    activities_directory: &Path,
    texts: &Translations,
) -> Option<UiAction> {
    let mut actions: Vec<Option<UiAction>> = Vec::new();
    ui.horizontal(|ui| {
        if let Some(notice) = notice {
            let color = match notice.kind {
                NoticeKind::Success => SUCCESS_COLOR,
                NoticeKind::Error => DANGER_COLOR,
            };
            draw_badge(ui, &notice.text, color);
            let dismiss = egui::Button::new(texts.dismiss_button).small();
            actions.push(action_button(
                ui,
                dismiss,
                texts.dismiss_button,
                UiAction::DismissNotice,
            ));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let about = styled_button(texts.about_button, ButtonKind::Secondary);
            actions.push(action_button(
                ui,
                about,
                texts.about_help,
                UiAction::ShowAbout,
            ));

            let folder_help = fill_placeholders(
                texts.open_folder_help,
                &[("path", &activities_directory.display().to_string())],
            );
            let folder = styled_button(texts.open_folder_button, ButtonKind::Secondary);
            actions.push(action_button(
                ui,
                folder,
                &folder_help,
                UiAction::OpenActivitiesFolder,
            ));
        });
    });
    actions.into_iter().flatten().next()
}
