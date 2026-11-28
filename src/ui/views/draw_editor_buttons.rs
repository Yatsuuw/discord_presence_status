//! Drawing of the action bar of the activity editor.

use eframe::egui::{self, Align, Button, Layout, RichText};

use crate::i18n::Translations;
use crate::ui::UiAction;
use crate::ui::views::{ButtonKind, action_button, styled_button};

/// Draws the Start / Stop, Save and Delete buttons.
///
/// "Start on Discord" is the main action; it becomes "Stop" while the
/// activity is displayed.
pub fn draw_editor_buttons(
    ui: &mut egui::Ui,
    is_active: bool,
    texts: &Translations,
) -> Option<UiAction> {
    let mut actions: Vec<Option<UiAction>> = Vec::new();
    ui.horizontal(|ui| {
        let (main, main_kind, main_help, main_action) = if is_active {
            (
                texts.stop_button,
                ButtonKind::Danger,
                texts.stop_help,
                UiAction::StopPresence,
            )
        } else {
            (
                texts.start_button,
                ButtonKind::Primary,
                texts.start_help,
                UiAction::StartPresence,
            )
        };
        actions.push(action_button(
            ui,
            styled_button(main, main_kind),
            main_help,
            main_action,
        ));

        let save_help = if is_active {
            texts.save_help_active
        } else {
            texts.save_help
        };
        let save = styled_button(texts.save_button, ButtonKind::Secondary);
        actions.push(action_button(ui, save, save_help, UiAction::Save));

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let label =
                RichText::new(texts.delete_activity_button).color(ui.visuals().error_fg_color);
            let delete = Button::new(label).frame(false);
            actions.push(action_button(
                ui,
                delete,
                texts.delete_help,
                UiAction::RequestDelete,
            ));
        });
    });
    actions.into_iter().flatten().next()
}
