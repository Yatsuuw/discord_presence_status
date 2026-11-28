//! The per-frame entry point of the user interface.

use std::time::Duration;

use eframe::egui::{self, CentralPanel, Panel};

use crate::i18n::translations_for;
use crate::presence::{PresenceStatus, current_unix_millis};
use crate::storage::find_activity;
use crate::ui::UiAction;
use crate::ui::actions::{
    apply_action, poll_presence_status, poll_tray_commands, request_missing_artwork, sync_tray_menu,
};
use crate::ui::state::{Dialog, PresenceApp};
use crate::ui::views::{
    detect_hide_to_tray, draw_about_dialog, draw_activity_editor, draw_delete_dialog, draw_footer,
    draw_header, draw_import_dialog, draw_sidebar, draw_welcome, format_elapsed, panel_frame,
    preview_image_uri,
};

/// Width of the side panel, in logical pixels.
const SIDEBAR_WIDTH: f32 = 290.0;

/// How often the window refreshes while the Discord timer is running.
const TIMER_REFRESH: Duration = Duration::from_secs(1);

impl eframe::App for PresenceApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        poll_presence_status(self);
        request_missing_artwork(self);

        let mut actions: Vec<UiAction> = poll_tray_commands(self);
        actions.extend(detect_hide_to_tray(ui.ctx(), self));
        let active_folder = self.active.as_ref().map(|active| active.folder.clone());
        let texts = translations_for(self.language);

        Panel::top("header")
            .frame(panel_frame(ui, true))
            .show(ui, |ui| {
                actions.extend(draw_header(ui, &self.status, self.language, texts));
            });

        Panel::bottom("footer")
            .frame(panel_frame(ui, true))
            .show(ui, |ui| {
                actions.extend(draw_footer(
                    ui,
                    self.notice.as_ref(),
                    &self.activities_directory,
                    texts,
                ));
            });

        Panel::left("activities")
            .frame(panel_frame(ui, true))
            .exact_size(SIDEBAR_WIDTH)
            .show(ui, |ui| {
                let selected = self
                    .draft
                    .as_ref()
                    .and_then(|draft| draft.folder.as_deref());
                actions.extend(draw_sidebar(
                    ui,
                    &self.activities,
                    &self.load_errors,
                    selected,
                    active_folder.as_deref(),
                    &self.artwork,
                    texts,
                ));
            });

        let elapsed = match &self.status {
            PresenceStatus::Active {
                started_at_millis, ..
            } => format_elapsed(current_unix_millis() - started_at_millis),
            _ => format_elapsed(0),
        };
        let activities = &self.activities;
        let artwork = &self.artwork;
        CentralPanel::default()
            .frame(panel_frame(ui, false))
            .show(ui, |ui| match &mut self.draft {
                Some(draft) => {
                    let saved = draft
                        .folder
                        .as_deref()
                        .and_then(|folder| find_activity(activities, folder));
                    let image = preview_image_uri(draft, saved, artwork);
                    let is_active = draft.folder.is_some() && draft.folder == active_folder;
                    let elapsed = if is_active { elapsed.as_str() } else { "00:00" };
                    actions.extend(draw_activity_editor(
                        ui,
                        draft,
                        is_active,
                        image.as_deref(),
                        elapsed,
                        texts,
                    ));
                }
                None => actions.extend(draw_welcome(ui, texts)),
            });

        let context = ui.ctx().clone();
        match self.dialog {
            Some(Dialog::DeleteConfirmation) => {
                let name = self.draft.as_ref().map_or("", |draft| draft.name.as_str());
                actions.extend(draw_delete_dialog(&context, name, texts));
            }
            Some(Dialog::About) => actions.extend(draw_about_dialog(&context, texts)),
            Some(Dialog::ImportConflicts) => {
                let conflicts = self
                    .pending_import
                    .as_ref()
                    .map_or(&[][..], |pending| &pending.conflicts);
                actions.extend(draw_import_dialog(&context, conflicts, texts));
            }
            None => {}
        }

        for action in actions {
            apply_action(self, action, &context);
        }

        sync_tray_menu(self);

        if matches!(self.status, PresenceStatus::Active { .. }) {
            context.request_repaint_after(TIMER_REFRESH);
        }
    }
}
