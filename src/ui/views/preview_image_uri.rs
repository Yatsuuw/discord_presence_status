//! Choice of the picture of the Discord preview.

use crate::artwork::{SharedArtworkCache, discord_image_url};
use crate::storage::StoredActivity;
use crate::ui::state::ActivityDraft;
use crate::ui::views::local_image_uri;

/// Returns the picture of the preview: the image Discord displays for the
/// saved version of the activity (`saved`), or else the local image of the
/// form.
///
/// The Discord image of the saved version is used rather than the text being
/// typed, so that nothing is downloaded at every keystroke.
#[must_use]
pub fn preview_image_uri(
    draft: &ActivityDraft,
    saved: Option<&StoredActivity>,
    artwork: &SharedArtworkCache,
) -> Option<String> {
    saved
        .and_then(|stored| discord_image_url(&stored.activity, artwork))
        .or_else(|| draft.preview_image.as_deref().map(local_image_uri))
}
