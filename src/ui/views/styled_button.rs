//! Creation of buttons with a consistent look.

use eframe::egui::{Button, RichText, Stroke, vec2};

use crate::ui::theme::{ACCENT_COLOR, ACCENT_TEXT_COLOR, DANGER_COLOR};
use crate::ui::views::ButtonKind;

/// Smallest width of a button, in logical pixels.
const MIN_BUTTON_WIDTH: f32 = 96.0;

/// Smallest height of a button, in logical pixels (comfortable target).
const MIN_BUTTON_HEIGHT: f32 = 36.0;

/// Returns a button labelled `text` with the look of `kind`.
pub fn styled_button(text: &str, kind: ButtonKind) -> Button<'static> {
    let label = RichText::new(text.to_owned());
    let button = match kind {
        ButtonKind::Primary => Button::new(label.color(ACCENT_TEXT_COLOR))
            .fill(ACCENT_COLOR)
            .stroke(Stroke::NONE),
        ButtonKind::Secondary => Button::new(label),
        ButtonKind::Danger => Button::new(label.color(ACCENT_TEXT_COLOR))
            .fill(DANGER_COLOR)
            .stroke(Stroke::NONE),
    };
    button.min_size(vec2(MIN_BUTTON_WIDTH, MIN_BUTTON_HEIGHT))
}
