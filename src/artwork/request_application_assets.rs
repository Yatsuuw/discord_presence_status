//! Download of the image list of a Discord application.

use crate::activity::is_valid_application_id;
use crate::artwork::{
    ArtworkLookup, SharedArtworkCache, application_assets_url, parse_application_assets,
};
use crate::presence::RepaintNotifier;

/// Starts downloading the images of `application_id` unless they are already
/// known or being downloaded. `on_done` is called once the answer arrived.
///
/// The download runs in the background and never blocks the interface.
pub fn request_application_assets(
    cache: &SharedArtworkCache,
    application_id: &str,
    on_done: RepaintNotifier,
) {
    if !is_valid_application_id(application_id) {
        return;
    }
    let Ok(mut known) = cache.lock() else {
        return;
    };
    if known.contains_key(application_id) {
        return;
    }
    known.insert(application_id.to_owned(), ArtworkLookup::Loading);
    drop(known);

    let cache = std::sync::Arc::clone(cache);
    let application_id = application_id.to_owned();
    let request = ehttp::Request::get(application_assets_url(&application_id));
    ehttp::fetch(request, move |result| {
        let lookup = result
            .ok()
            .filter(|response| response.ok)
            .and_then(|response| parse_application_assets(&response.bytes))
            .map_or(ArtworkLookup::Unavailable, ArtworkLookup::Ready);
        if let Ok(mut known) = cache.lock() {
            known.insert(application_id, lookup);
        }
        on_done();
    });
}
