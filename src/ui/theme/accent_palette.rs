//! Colors carrying a meaning, identical in light and dark modes.
//!
//! They are used for fills, dots and borders, never for small text: each one
//! keeps a contrast ratio of at least 3:1 on both surfaces, the minimum for
//! user interface components (WCAG 2.2, 1.4.11). Text drawn on them uses
//! [`ACCENT_TEXT_COLOR`].

use eframe::egui::Color32;

/// Main action color (indigo, taken from the application icon).
pub const ACCENT_COLOR: Color32 = Color32::from_rgb(79, 70, 229);

/// Text drawn on the accent color.
pub const ACCENT_TEXT_COLOR: Color32 = Color32::WHITE;

/// Something works: activity displayed, save succeeded.
pub const SUCCESS_COLOR: Color32 = Color32::from_rgb(22, 163, 74);

/// Something is pending: waiting for Discord.
pub const WARNING_COLOR: Color32 = Color32::from_rgb(217, 119, 6);

/// Something failed, or an action destroys data.
pub const DANGER_COLOR: Color32 = Color32::from_rgb(220, 38, 38);

/// Nothing is happening.
pub const IDLE_COLOR: Color32 = Color32::from_rgb(100, 116, 139);
