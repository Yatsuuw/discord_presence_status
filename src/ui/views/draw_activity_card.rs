//! Drawing of one activity in the side list.

use eframe::egui::{
    self, Color32, CornerRadius, Frame, Margin, RichText, Role, Sense, StrokeKind, WidgetInfo,
};

use crate::i18n::{Translations, activity_kind_label};
use crate::storage::{StoredActivity, local_image_path};
use crate::ui::theme::{ACCENT_COLOR, CONTROL_RADIUS, SUCCESS_COLOR};
use crate::ui::views::{draw_activity_avatar, draw_status_dot};

/// Size of the picture of a card, in logical pixels.
const AVATAR_SIZE: f32 = 36.0;

/// Opacity of the accent tint marking the selected card.
const SELECTED_TINT: f32 = 0.22;

/// Draws a clickable card for `stored` and tells whether it was clicked.
///
/// The card shows the activity picture, its name and its type, or "Live on
/// Discord" when it is the displayed activity. Screen readers announce it as
/// a selectable item named after the activity.
pub fn draw_activity_card(
    ui: &mut egui::Ui,
    stored: &StoredActivity,
    is_selected: bool,
    is_active: bool,
    texts: &Translations,
) -> bool {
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
                let image = local_image_path(stored);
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
    let response = ui.interact(rect, card.response.id.with("card"), Sense::click());
    response.widget_info(|| {
        WidgetInfo::selected(Role::Button, true, is_selected, &stored.activity.name)
    });
    if response.hovered() && !is_selected {
        let stroke = ui.visuals().widgets.hovered.bg_stroke;
        ui.painter()
            .rect_stroke(rect, corner_radius, stroke, StrokeKind::Inside);
    }
    response.clicked()
}
