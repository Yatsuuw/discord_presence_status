//! Preparation of the system file dialogs.

/// Returns a system file dialog titled `title`, showing only the files with
/// one of `extensions`, described as `filter_name`.
#[must_use]
pub fn file_dialog(title: &str, filter_name: &str, extensions: &[&str]) -> rfd::FileDialog {
    rfd::FileDialog::new()
        .set_title(title)
        .add_filter(filter_name, extensions)
}
