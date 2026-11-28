//! Drawing of the activity editor (central panel).

use eframe::egui::{self, Panel, RichText, ScrollArea, TextStyle};

use crate::i18n::Translations;
use crate::ui::UiAction;
use crate::ui::state::ActivityDraft;
use crate::ui::theme::{SECTION_GAP, SUCCESS_COLOR};
use crate::ui::views::{
    draw_activity_form, draw_activity_preview, draw_badge, draw_editor_buttons,
};

/// Address of the Discord Developer Portal.
const DEVELOPER_PORTAL_URL: &str = "https://discord.com/developers/applications";

/// Width from which the preview sits next to the form instead of above it.
const SIDE_BY_SIDE_WIDTH: f32 = 760.0;

/// Share of the width given to the form when the preview is beside it.
const FORM_SHARE: f32 = 0.6;

/// Draws the editor: title, form, live preview and a pinned action bar.
///
/// * `is_active`: this activity is the one displayed on Discord;
/// * `image`: the picture of the preview;
/// * `elapsed`: its Discord timer, shown in the preview.
pub fn draw_activity_editor(
    ui: &mut egui::Ui,
    draft: &mut ActivityDraft,
    is_active: bool,
    image: Option<&str>,
    elapsed: &str,
    texts: &Translations,
) -> Option<UiAction> {
    let mut actions: Vec<Option<UiAction>> = Vec::new();

    Panel::bottom("editor_actions").show(ui, |ui| {
        ui.add_space(10.0);
        actions.push(draw_editor_buttons(ui, is_active, texts));
        ui.add_space(10.0);
    });

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let title = if draft.folder.is_some() {
                    texts.editor_title_edit
                } else {
                    texts.editor_title_new
                };
                ui.label(RichText::new(title).text_style(TextStyle::Heading));
                if is_active {
                    draw_badge(ui, texts.live_badge, SUCCESS_COLOR);
                }
            });
            ui.weak(texts.required_hint);
            ui.add_space(SECTION_GAP);

            if ui.available_width() >= SIDE_BY_SIDE_WIDTH {
                let form_width = ui.available_width() * FORM_SHARE;
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(form_width);
                        actions.push(draw_activity_form(ui, draft, texts));
                    });
                    ui.add_space(SECTION_GAP);
                    ui.vertical(|ui| draw_activity_preview(ui, draft, image, elapsed, texts));
                });
            } else {
                draw_activity_preview(ui, draft, image, elapsed, texts);
                ui.add_space(SECTION_GAP);
                actions.push(draw_activity_form(ui, draft, texts));
            }

            ui.add_space(SECTION_GAP);
            ui.hyperlink_to(texts.portal_link, DEVELOPER_PORTAL_URL);
            ui.add_space(SECTION_GAP);
        });

    actions.into_iter().flatten().next()
}
