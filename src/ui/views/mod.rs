//! Drawing of the user interface.
//!
//! Views only read the state (and edit form fields in place); they report
//! everything else as [`UiAction`](crate::ui::UiAction)s. Small building
//! blocks ([`styled_button`], [`card_frame`], [`draw_field`], [`draw_modal`]…)
//! give every screen the same look and behaviour.

mod action_button;
mod button_kind;
mod card_frame;
mod card_image_uri;
mod describe_status;
mod detect_hide_to_tray;
mod draw_about_dialog;
mod draw_activity_avatar;
mod draw_activity_card;
mod draw_activity_editor;
mod draw_activity_form;
mod draw_activity_menu;
mod draw_activity_preview;
mod draw_badge;
mod draw_delete_dialog;
mod draw_editor_buttons;
mod draw_field;
mod draw_footer;
mod draw_header;
mod draw_identity_section;
mod draw_image_picker;
mod draw_image_section;
mod draw_import_dialog;
mod draw_language_selector;
mod draw_modal;
mod draw_section;
mod draw_sidebar;
mod draw_status_dot;
mod draw_text_field;
mod draw_text_fields;
mod draw_text_section;
mod draw_welcome;
mod draw_welcome_step;
mod format_elapsed;
mod local_image_uri;
mod panel_frame;
mod preview_image_uri;
mod status_display;
mod styled_button;
mod text_field_spec;

pub use action_button::action_button;
pub use button_kind::ButtonKind;
pub use card_frame::card_frame;
pub use card_image_uri::card_image_uri;
pub use describe_status::describe_status;
pub use detect_hide_to_tray::detect_hide_to_tray;
pub use draw_about_dialog::draw_about_dialog;
pub use draw_activity_avatar::draw_activity_avatar;
pub use draw_activity_card::draw_activity_card;
pub use draw_activity_editor::draw_activity_editor;
pub use draw_activity_form::draw_activity_form;
pub use draw_activity_menu::draw_activity_menu;
pub use draw_activity_preview::draw_activity_preview;
pub use draw_badge::draw_badge;
pub use draw_delete_dialog::draw_delete_dialog;
pub use draw_editor_buttons::draw_editor_buttons;
pub use draw_field::draw_field;
pub use draw_footer::draw_footer;
pub use draw_header::draw_header;
pub use draw_identity_section::draw_identity_section;
pub use draw_image_picker::draw_image_picker;
pub use draw_image_section::draw_image_section;
pub use draw_import_dialog::draw_import_dialog;
pub use draw_language_selector::draw_language_selector;
pub use draw_modal::draw_modal;
pub use draw_section::draw_section;
pub use draw_sidebar::draw_sidebar;
pub use draw_status_dot::draw_status_dot;
pub use draw_text_field::draw_text_field;
pub use draw_text_fields::draw_text_fields;
pub use draw_text_section::draw_text_section;
pub use draw_welcome::draw_welcome;
pub use draw_welcome_step::draw_welcome_step;
pub use format_elapsed::format_elapsed;
pub use local_image_uri::local_image_uri;
pub use panel_frame::panel_frame;
pub use preview_image_uri::preview_image_uri;
pub use status_display::StatusDisplay;
pub use styled_button::styled_button;
pub use text_field_spec::TextFieldSpec;
