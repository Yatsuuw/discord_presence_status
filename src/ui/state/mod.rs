//! The data the user interface keeps between frames.

mod active_presence;
mod activity_draft;
mod dialog;
mod draft_from_stored;
mod draft_to_activity;
mod keeps_running_in_tray;
mod notice;
mod notice_kind;
mod optional_text;
mod pending_import;
mod presence_app;
mod presence_handover_of;
mod repaint_target;
mod tray_wake_up;
mod window_exit;

pub use active_presence::ActivePresence;
pub use activity_draft::ActivityDraft;
pub use dialog::Dialog;
pub use draft_from_stored::draft_from_stored;
pub use draft_to_activity::draft_to_activity;
pub use keeps_running_in_tray::keeps_running_in_tray;
pub use notice::Notice;
pub use notice_kind::NoticeKind;
pub use optional_text::optional_text;
pub use pending_import::PendingImport;
pub use presence_app::PresenceApp;
pub use presence_handover_of::presence_handover_of;
pub use repaint_target::RepaintTarget;
pub use tray_wake_up::TrayWakeUp;
pub use window_exit::WindowExit;
