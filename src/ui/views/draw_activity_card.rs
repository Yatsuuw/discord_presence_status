//! Drawing of one activity in the side list.

use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Frame, Margin, RichText, Role, Sense, StrokeKind,
    WidgetInfo,
};

use crate::artwork::SharedArtworkCache;
use crate::i18n::{Translations, activity_kind_label};
use crate::storage::StoredActivity;
use crate::ui::UiAction;
use crate::ui::theme::{ACCENT_COLOR, CONTROL_RADIUS, SUCCESS_COLOR};
use crate::ui::views::{card_image_uri, draw_activity_avatar, draw_activity_menu, draw_status_dot};

/// Size of the picture of a card, in logical pixels.
const AVATAR_SIZE: f32 = 36.0;

/// Opacity of the accent tint marking the selected card.
const SELECTED_TINT: f32 = 0.22;

/// Draws a clickable card for `stored` and returns the action chosen on it:
/// a click opens the activity, a right click offers to start, stop or delete
/// it.
///
/// The card shows the activity picture, its name and its type, or "Live on
/// Discord" when it is the displayed activity. Screen readers announce it as
/// a selectable item named after the activity.
pub fn draw_activity_card(
    ui: &mut egui::Ui,
    stored: &StoredActivity,
    is_selected: bool,
    is_active: bool,
    artwork: &SharedArtworkCache,
    texts: &Translations,
) -> Option<UiAction> {
    let corner_radius = CornerRadius::same(CONTROL_RADIUS);
    let fill = if is_selected {
        ACCENT_COLOR.gamma_multiply(SELECTED_TINT)
    } else {
        Color32::TRANSPARENT
    };
    let card = Frame::new()
        .fill(fill)
        .corner_radius(corner_radius)
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let image = card_image_uri(stored, artwork);
                draw_activity_avatar(ui, image.as_deref(), &stored.activity.name, AVATAR_SIZE);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(RichText::new(&stored.activity.name).strong());
                    if is_active {
                        ui.horizontal(|ui| {
                            draw_status_dot(ui, SUCCESS_COLOR);
                            ui.small(texts.live_badge);
                        });
                    } else {
                        ui.small(activity_kind_label(stored.activity.kind, texts));
                    }
                });
            });
        });

    let rect = card.response.rect;
    let response = ui
        .interact(rect, card.response.id.with("card"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(texts.activity_menu_help);
    response.widget_info(|| {
        WidgetInfo::selected(Role::Button, true, is_selected, &stored.activity.name)
    });
    if response.hovered() && !is_selected {
        let stroke = ui.visuals().widgets.hovered.bg_stroke;
        ui.painter()
            .rect_stroke(rect, corner_radius, stroke, StrokeKind::Inside);
    }

    let mut chosen = None;
    response.context_menu(|ui| {
        chosen = draw_activity_menu(ui, &stored.folder, is_active, texts);
    });
    chosen.or_else(|| {
        response
            .clicked()
            .then(|| UiAction::Select(stored.folder.clone()))
    })
}
