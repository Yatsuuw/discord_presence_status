//! Reading of the image list returned by Discord.

use std::collections::HashMap;

use serde::Deserialize;

/// One image of a Discord application, as returned by Discord.
#[derive(Deserialize)]
struct Asset {
    /// Identifier used in the image address.
    id: String,
    /// Key typed by the user in the "Discord image" field.
    name: String,
}

/// Turns Discord's JSON answer into a map of asset key → asset identifier.
///
/// Returns `None` when the answer is not the expected list (for example an
/// error message for an unknown application).
#[must_use]
pub fn parse_application_assets(json: &[u8]) -> Option<HashMap<String, String>> {
    let assets: Vec<Asset> = serde_json::from_slice(json).ok()?;
    Some(
        assets
            .into_iter()
            .map(|asset| (asset.name, asset.id))
            .collect(),
    )
}
