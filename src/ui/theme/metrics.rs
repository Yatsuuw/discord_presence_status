//! Sizes shared by the whole interface, in logical pixels.

/// Rounding of cards and dialogs.
pub const CARD_RADIUS: u8 = 12;

/// Rounding of buttons, fields and badges.
pub const CONTROL_RADIUS: u8 = 8;

/// Inner margin of cards.
pub const CARD_PADDING: i8 = 18;

/// Inner margin of the window panels.
pub const PANEL_PADDING: i8 = 16;

/// Vertical space between two cards.
pub const SECTION_GAP: f32 = 16.0;

/// Name of the text style of card and panel titles.
pub const SUBHEADING_TEXT_STYLE: &str = "subheading";

/// Font family used for headings (a semi-bold face when available).
pub const HEADING_FONT_FAMILY: &str = "heading";
