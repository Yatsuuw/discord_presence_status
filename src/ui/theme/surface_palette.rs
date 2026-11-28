//! Definition of [`SurfacePalette`] and the light and dark palettes.

use eframe::egui::Color32;

/// The neutral colors of one mode (light or dark).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SurfacePalette {
    /// Background of the window panels.
    pub background: Color32,
    /// Background of cards and dialogs.
    pub card: Color32,
    /// Background of text fields.
    pub field: Color32,
    /// Background of buttons at rest.
    pub control: Color32,
    /// Background of hovered buttons.
    pub control_hovered: Color32,
    /// Borders of cards and controls.
    pub border: Color32,
    /// Main text (contrast above 7:1 on `background` and `card`).
    pub text: Color32,
    /// Secondary text (contrast above 4.5:1 on `background` and `card`).
    pub weak_text: Color32,
    /// Accent color for links and focus rings (contrast above 4.5:1).
    pub accent_text: Color32,
    /// Red for text such as destructive actions (contrast above 4.5:1).
    pub danger_text: Color32,
}

/// Colors of the dark mode.
pub const DARK_SURFACES: SurfacePalette = SurfacePalette {
    background: Color32::from_rgb(17, 19, 24),
    card: Color32::from_rgb(28, 31, 38),
    field: Color32::from_rgb(12, 14, 18),
    control: Color32::from_rgb(42, 46, 56),
    control_hovered: Color32::from_rgb(55, 60, 73),
    border: Color32::from_rgb(52, 57, 69),
    text: Color32::from_rgb(232, 234, 240),
    weak_text: Color32::from_rgb(160, 168, 184),
    accent_text: Color32::from_rgb(129, 140, 248),
    danger_text: Color32::from_rgb(248, 113, 113),
};

/// Colors of the light mode.
pub const LIGHT_SURFACES: SurfacePalette = SurfacePalette {
    background: Color32::from_rgb(244, 245, 248),
    card: Color32::WHITE,
    field: Color32::from_rgb(249, 250, 251),
    control: Color32::from_rgb(233, 235, 240),
    control_hovered: Color32::from_rgb(220, 223, 230),
    border: Color32::from_rgb(214, 218, 226),
    text: Color32::from_rgb(24, 27, 33),
    weak_text: Color32::from_rgb(84, 93, 107),
    accent_text: Color32::from_rgb(67, 56, 202),
    danger_text: Color32::from_rgb(185, 28, 28),
};
