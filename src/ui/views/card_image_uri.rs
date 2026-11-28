//! Choice of the picture of an activity in the side list.

use crate::artwork::{SharedArtworkCache, discord_image_url};
use crate::storage::{StoredActivity, local_image_path};
use crate::ui::views::local_image_uri;

/// Returns the picture of `stored` in the side list: its local image, chosen
/// by the user to recognise it, or else the image Discord displays.
#[must_use]
pub fn card_image_uri(stored: &StoredActivity, artwork: &SharedArtworkCache) -> Option<String> {
    local_image_path(stored)
        .map(|path| local_image_uri(&path))
        .or_else(|| discord_image_url(&stored.activity, artwork))
}
