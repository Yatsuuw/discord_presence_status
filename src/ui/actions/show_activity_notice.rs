//! Display of a success message about one activity.

use crate::i18n::{Translations, fill_placeholders, translations_for};
use crate::ui::actions::show_success;
use crate::ui::state::PresenceApp;

/// Shows the message chosen by `template` (such as `notice_saved`) with the
/// activity `name` in place of its `{name}` placeholder.
pub fn show_activity_notice(
    app: &mut PresenceApp,
    template: fn(&Translations) -> &'static str,
    name: &str,
) {
    let text = fill_placeholders(template(translations_for(app.language)), &[("name", name)]);
    show_success(app, text);
}
