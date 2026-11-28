//! Application of the theme to a window.

use eframe::egui::{self, Theme, Visuals};

use crate::ui::theme::{
    DARK_SURFACES, LIGHT_SURFACES, build_visuals, configure_interaction, configure_spacing,
    configure_text_styles, install_fonts,
};

/// Configures `context` with the application's fonts, sizes and colors, for
/// both light and dark modes. The mode follows the Windows setting.
pub fn apply_theme(context: &egui::Context) {
    install_fonts(context);
    context.all_styles_mut(|style| {
        configure_text_styles(style);
        configure_spacing(style);
        configure_interaction(style);
    });
    context.set_visuals_of(Theme::Dark, build_visuals(Visuals::dark(), &DARK_SURFACES));
    context.set_visuals_of(
        Theme::Light,
        build_visuals(Visuals::light(), &LIGHT_SURFACES),
    );
}
