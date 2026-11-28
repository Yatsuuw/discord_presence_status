//! Drawing of the side panel: actions and activity list.

use std::path::Path;

use eframe::egui::{self, Align, Button, Layout, RichText, ScrollArea, TextStyle, vec2};

use crate::artwork::SharedArtworkCache;
use crate::i18n::Translations;
use crate::storage::StoredActivity;
use crate::ui::UiAction;
use crate::ui::theme::{DANGER_COLOR, SUBHEADING_TEXT_STYLE};
use crate::ui::views::{
    ButtonKind, action_button, draw_activity_card, draw_status_dot, styled_button,
};

/// Height of the main button of the panel, in logical pixels.
const NEW_BUTTON_HEIGHT: f32 = 40.0;

/// Draws the side panel and returns the action the user triggered.
///
/// * `selected`: folder of the activity open in the editor;
/// * `active`: folder of the activity displayed on Discord.
pub fn draw_sidebar(
    ui: &mut egui::Ui,
    activities: &[StoredActivity],
    load_errors: &[String],
    selected: Option<&Path>,
    active: Option<&Path>,
    artwork: &SharedArtworkCache,
    texts: &Translations,
) -> Option<UiAction> {
    let mut actions: Vec<Option<UiAction>> = Vec::new();

    ui.horizontal(|ui| {
        let heading = TextStyle::Name(SUBHEADING_TEXT_STYLE.into());
        ui.label(RichText::new(texts.activities_heading).text_style(heading));
        ui.weak(activities.len().to_string());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let reload = Button::new(texts.reload_button).small();
            actions.push(action_button(
                ui,
                reload,
                texts.reload_help,
                UiAction::Reload,
            ));
        });
    });
    ui.add_space(6.0);

    let new_button = styled_button(texts.new_activity_button, ButtonKind::Primary)
        .min_size(vec2(ui.available_width(), NEW_BUTTON_HEIGHT));
    actions.push(action_button(
        ui,
        new_button,
        texts.new_activity_help,
        UiAction::NewActivity,
    ));

    ui.columns(2, |columns| {
        let import = styled_button(texts.import_button, ButtonKind::Secondary)
            .min_size(vec2(columns[0].available_width(), 0.0));
        actions.push(action_button(
            &mut columns[0],
            import,
            texts.import_help,
            UiAction::ImportActivities,
        ));

        let can_export = !activities.is_empty();
        let help = if can_export {
            texts.export_help
        } else {
            texts.export_disabled_help
        };
        let export = styled_button(texts.export_button, ButtonKind::Secondary)
            .min_size(vec2(columns[1].available_width(), 0.0));
        let exported = columns[1]
            .add_enabled(can_export, export)
            .on_hover_text(help)
            .on_disabled_hover_text(help)
            .clicked();
        actions.push(exported.then_some(UiAction::ExportActivities));
    });
    ui.add_space(8.0);
    ui.separator();

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if activities.is_empty() {
                ui.add_space(8.0);
                ui.weak(texts.no_activity_yet);
            }
            for stored in activities {
                let is_selected = selected == Some(stored.folder.as_path());
                let is_active = active == Some(stored.folder.as_path());
                actions.push(draw_activity_card(
                    ui,
                    stored,
                    is_selected,
                    is_active,
                    artwork,
                    texts,
                ));
            }
            for error in load_errors {
                ui.add_space(6.0);
                ui.horizontal_top(|ui| {
                    draw_status_dot(ui, DANGER_COLOR);
                    ui.add(egui::Label::new(RichText::new(error).small()).wrap());
                });
            }
        });

    actions.into_iter().flatten().next()
}
