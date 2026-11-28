//! Choice of the fonts of the interface.

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

use crate::ui::theme::HEADING_FONT_FAMILY;

/// Regular and semi-bold faces of Segoe UI, the Windows interface font.
const SYSTEM_FONTS: [(&str, &str); 2] = [
    ("segoe-ui", "segoeui.ttf"),
    ("segoe-ui-semibold", "seguisb.ttf"),
];

/// Uses Segoe UI, the font of Windows itself, when it is installed: it is
/// designed for screen readability and matches the rest of the system.
///
/// The font is read from the user's Windows installation, never shipped with
/// the application. egui's built-in fonts stay as a fallback, so every
/// character remains displayable on any system.
pub fn install_fonts(context: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let fonts_folder =
        std::env::var_os("WINDIR").map(|windows| PathBuf::from(windows).join("Fonts"));

    let mut loaded = Vec::new();
    for (name, file) in SYSTEM_FONTS {
        let font_bytes = fonts_folder
            .as_ref()
            .and_then(|folder| std::fs::read(folder.join(file)).ok());
        if let Some(font_bytes) = font_bytes {
            fonts
                .font_data
                .insert(name.to_owned(), Arc::new(FontData::from_owned(font_bytes)));
            loaded.push(name);
        }
    }

    let fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let regular = loaded.iter().find(|name| **name == "segoe-ui").copied();
    let semibold = loaded
        .iter()
        .find(|name| **name == "segoe-ui-semibold")
        .copied()
        .or(regular);

    let family_of = |preferred: Option<&str>| {
        preferred
            .map(str::to_owned)
            .into_iter()
            .chain(fallback.iter().cloned())
            .collect::<Vec<_>>()
    };
    fonts
        .families
        .insert(FontFamily::Proportional, family_of(regular));
    fonts.families.insert(
        FontFamily::Name(HEADING_FONT_FAMILY.into()),
        family_of(semibold),
    );
    context.set_fonts(fonts);
}
