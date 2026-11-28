//! The application icon embedded in the executable.

/// The application icon, as a 256×256 PNG embedded at compile time.
#[must_use]
pub fn window_icon_png() -> &'static [u8] {
    include_bytes!("../../assets/icons/app.png")
}
