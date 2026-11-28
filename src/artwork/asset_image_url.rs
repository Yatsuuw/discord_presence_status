//! Address of an image uploaded in the Discord Developer Portal.

/// Returns the address of the image `asset_id` of an application.
///
/// ```
/// use discord_presence_status::artwork::asset_image_url;
///
/// assert_eq!(
///     asset_image_url("123", "456"),
///     "https://cdn.discordapp.com/app-assets/123/456.png"
/// );
/// ```
#[must_use]
pub fn asset_image_url(application_id: &str, asset_id: &str) -> String {
    format!("https://cdn.discordapp.com/app-assets/{application_id}/{asset_id}.png")
}
