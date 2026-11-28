//! Address of the image Discord shows for an activity.

use crate::activity::Activity;
use crate::artwork::{ArtworkLookup, SharedArtworkCache, asset_image_url};

/// Returns the address of the "Discord image" of `activity`, if it can be
/// known: the `https://` address itself, or the address of an uploaded image
/// whose key is already in `cache`.
#[must_use]
pub fn discord_image_url(activity: &Activity, cache: &SharedArtworkCache) -> Option<String> {
    let reference = activity.large_image.as_deref()?.trim();
    if reference.starts_with("https://") {
        return Some(reference.to_owned());
    }
    let known = cache.lock().ok()?;
    match known.get(&activity.application_id)? {
        ArtworkLookup::Ready(assets) => assets
            .get(reference)
            .map(|asset_id| asset_image_url(&activity.application_id, asset_id)),
        ArtworkLookup::Loading | ArtworkLookup::Unavailable => None,
    }
}
