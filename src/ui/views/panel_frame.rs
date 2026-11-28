//! The frame of the window panels.

use eframe::egui::{self, Frame, Margin};

use crate::ui::theme::PANEL_PADDING;

/// Returns the frame of a window panel.
///
/// `raised` panels (header, side panel, footer) use the card surface so they
/// stand out from the background of the main area.
pub fn panel_frame(ui: &egui::Ui, raised: bool) -> Frame {
    let visuals = ui.visuals();
    let fill = if raised {
        visuals.window_fill
    } else {
        visuals.panel_fill
    };
    Frame::new()
        .fill(fill)
        .inner_margin(Margin::same(PANEL_PADDING))
}
