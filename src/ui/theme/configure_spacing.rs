//! Spacing and sizes of the controls.

use eframe::egui::{Margin, Style, vec2};

/// Gives the interface room to breathe and makes every control at least
/// 32 pixels high, an easy target for mouse and touch (WCAG 2.2, 2.5.8).
pub fn configure_spacing(style: &mut Style) {
    let spacing = &mut style.spacing;
    spacing.item_spacing = vec2(10.0, 10.0);
    spacing.button_padding = vec2(14.0, 7.0);
    spacing.interact_size = vec2(40.0, 32.0);
    spacing.window_margin = Margin::same(20);
    spacing.menu_margin = Margin::same(8);
    spacing.combo_height = 240.0;
    spacing.tooltip_width = 360.0;
    spacing.icon_width = 18.0;
    spacing.icon_spacing = 8.0;
}
