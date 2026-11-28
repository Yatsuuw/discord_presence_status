//! Conversion of an image path into an address egui can load.

use std::path::Path;

/// Returns the `file://` address of the image at `path`.
///
/// On Windows the address needs three slashes before the drive letter
/// (`file:///C:/…`): with only two, the drive letter is taken for a network
/// host and the image cannot be loaded.
///
/// ```
/// use std::path::Path;
/// use discord_presence_status::ui::views::local_image_uri;
///
/// # #[cfg(windows)]
/// assert_eq!(
///     local_image_uri(Path::new(r"C:\Activities\Rust\image.png")),
///     "file:///C:/Activities/Rust/image.png"
/// );
/// ```
#[must_use]
pub fn local_image_uri(path: &Path) -> String {
    let path = path.to_string_lossy();
    if cfg!(windows) {
        format!("file:///{}", path.replace('\\', "/"))
    } else {
        format!("file://{path}")
    }
}
