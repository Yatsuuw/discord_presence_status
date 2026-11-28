//! Font sizes of the interface.

use eframe::egui::{FontFamily, FontId, Style, TextStyle};

use crate::ui::theme::{HEADING_FONT_FAMILY, SUBHEADING_TEXT_STYLE};

/// Sets readable font sizes: 15 points for body text and buttons, never
/// below 13 points, and semi-bold headings.
pub fn configure_text_styles(style: &mut Style) {
    let heading = FontFamily::Name(HEADING_FONT_FAMILY.into());
    style.text_styles = [
        (TextStyle::Heading, FontId::new(22.0, heading.clone())),
        (
            TextStyle::Name(SUBHEADING_TEXT_STYLE.into()),
            FontId::new(17.0, heading),
        ),
        (TextStyle::Body, FontId::proportional(15.0)),
        (TextStyle::Button, FontId::proportional(15.0)),
        (TextStyle::Small, FontId::proportional(13.0)),
        (TextStyle::Monospace, FontId::monospace(14.0)),
    ]
    .into();
}
