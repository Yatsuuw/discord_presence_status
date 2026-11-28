//! Address of the image list of a Discord application.

/// Returns the public Discord address listing the images of an application.
///
/// ```
/// use discord_presence_status::artwork::application_assets_url;
///
/// assert_eq!(
///     application_assets_url("123"),
///     "https://discord.com/api/v10/oauth2/applications/123/assets"
/// );
/// ```
#[must_use]
pub fn application_assets_url(application_id: &str) -> String {
    format!("https://discord.com/api/v10/oauth2/applications/{application_id}/assets")
}
