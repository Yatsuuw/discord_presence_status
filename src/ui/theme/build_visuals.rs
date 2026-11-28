//! Construction of the colors and shapes of one mode.

use eframe::egui::{CornerRadius, Stroke, Visuals};

use crate::ui::theme::{ACCENT_COLOR, CARD_RADIUS, CONTROL_RADIUS, SurfacePalette};

/// Applies the application's colors and rounded shapes to `base`
/// (`Visuals::dark()` or `Visuals::light()`) using `surfaces`.
#[must_use]
pub fn build_visuals(mut base: Visuals, surfaces: &SurfacePalette) -> Visuals {
    let control_radius = CornerRadius::same(CONTROL_RADIUS);

    base.override_text_color = Some(surfaces.text);
    base.weak_text_color = Some(surfaces.weak_text);
    base.panel_fill = surfaces.background;
    base.window_fill = surfaces.card;
    base.window_stroke = Stroke::new(1.0, surfaces.border);
    base.window_corner_radius = CornerRadius::same(CARD_RADIUS);
    base.menu_corner_radius = control_radius;
    base.extreme_bg_color = surfaces.field;
    base.text_edit_bg_color = Some(surfaces.field);
    base.faint_bg_color = surfaces.card;
    base.hyperlink_color = surfaces.accent_text;
    base.error_fg_color = surfaces.danger_text;
    base.selection.bg_fill = ACCENT_COLOR.gamma_multiply(0.45);
    base.selection.stroke = Stroke::new(2.0, surfaces.accent_text);

    let widgets = &mut base.widgets;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, surfaces.border);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0, surfaces.text);
    for (state, fill) in [
        (&mut widgets.inactive, surfaces.control),
        (&mut widgets.hovered, surfaces.control_hovered),
        (&mut widgets.active, surfaces.control_hovered),
        (&mut widgets.open, surfaces.control_hovered),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.fg_stroke = Stroke::new(1.0, surfaces.text);
        state.corner_radius = control_radius;
        state.expansion = 0.0;
    }
    widgets.inactive.bg_stroke = Stroke::new(1.0, surfaces.border);
    widgets.hovered.bg_stroke = Stroke::new(1.0, surfaces.accent_text);
    widgets.active.bg_stroke = Stroke::new(1.5, surfaces.accent_text);
    widgets.noninteractive.corner_radius = control_radius;
    base
}
