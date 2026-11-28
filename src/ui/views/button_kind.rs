//! Definition of [`ButtonKind`], the visual weight of a button.

/// How prominent a button is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    /// The main action of a screen (accent color). At most one per area.
    Primary,
    /// An ordinary action.
    Secondary,
    /// An action that removes something (red).
    Danger,
}
