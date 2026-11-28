//! Drawing of the getting-started screen shown when no activity is open.

use eframe::egui::{self, RichText, TextStyle};

use crate::i18n::Translations;
use crate::ui::UiAction;
use crate::ui::views::{ButtonKind, action_button, card_frame, draw_welcome_step, styled_button};

/// Largest width of the welcome card, in logical pixels.
const CARD_WIDTH: f32 = 580.0;

/// Draws a welcome card, centred in the available space, with the three
/// steps to get started and buttons to create or import activities.
pub fn draw_welcome(ui: &mut egui::Ui, texts: &Translations) -> Option<UiAction> {
    let mut actions: Vec<Option<UiAction>> = Vec::new();
    let width = CARD_WIDTH.min(ui.available_width());
    ui.add_space((ui.available_height() / 8.0).max(16.0));
    ui.horizontal(|ui| {
        ui.add_space((ui.available_width() - width) / 2.0);
        ui.vertical(|ui| {
            ui.set_width(width);
            card_frame(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(texts.welcome_title).text_style(TextStyle::Heading));
                ui.label(texts.welcome_text);
                ui.add_space(14.0);
                ui.label(RichText::new(texts.welcome_steps_title).strong());
                ui.add_space(4.0);
                let steps = [
                    texts.welcome_step_portal,
                    texts.welcome_step_create,
                    texts.welcome_step_start,
                ];
                for (number, step) in (1..).zip(steps) {
                    draw_welcome_step(ui, number, step);
                }
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    let create = styled_button(texts.new_activity_button, ButtonKind::Primary);
                    actions.push(action_button(
                        ui,
                        create,
                        texts.new_activity_help,
                        UiAction::NewActivity,
                    ));
                    let import = styled_button(texts.welcome_import_button, ButtonKind::Secondary);
                    actions.push(action_button(
                        ui,
                        import,
                        texts.import_help,
                        UiAction::ImportActivities,
                    ));
                });
            });
        });
    });
    actions.into_iter().flatten().next()
}
