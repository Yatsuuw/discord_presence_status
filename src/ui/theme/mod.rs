//! The visual identity of the interface: colors, fonts, sizes and spacing.
//!
//! [`apply_theme`] configures an egui context once per window. Light and
//! dark modes share the same rules ([`build_visuals`]) applied to two
//! [`SurfacePalette`]s, and follow the Windows setting.

mod accent_palette;
mod apply_theme;
mod build_visuals;
mod configure_interaction;
mod configure_spacing;
mod configure_text_styles;
mod install_fonts;
mod metrics;
mod surface_palette;

pub use accent_palette::{
    ACCENT_COLOR, ACCENT_TEXT_COLOR, DANGER_COLOR, IDLE_COLOR, SUCCESS_COLOR, WARNING_COLOR,
};
pub use apply_theme::apply_theme;
pub use build_visuals::build_visuals;
pub use configure_interaction::configure_interaction;
pub use configure_spacing::configure_spacing;
pub use configure_text_styles::configure_text_styles;
pub use install_fonts::install_fonts;
pub use metrics::{
    CARD_PADDING, CARD_RADIUS, CONTROL_RADIUS, HEADING_FONT_FAMILY, PANEL_PADDING, SECTION_GAP,
    SUBHEADING_TEXT_STYLE,
};
pub use surface_palette::{DARK_SURFACES, LIGHT_SURFACES, SurfacePalette};
