//! The images Discord displays next to an activity.
//!
//! The "Discord image" of an activity is either a public `https://` address,
//! used as is, or the key of an image uploaded in the Developer Portal. A key
//! is turned into an address by asking Discord, once per application, for
//! the list of its images (a public endpoint, no account needed):
//!
//! ```text
//! GET https://discord.com/api/v10/oauth2/applications/<id>/assets
//!   → [{ "id": "1170…", "name": "rust_logo", … }]
//! https://cdn.discordapp.com/app-assets/<id>/1170….png
//! ```
//!
//! Only the open window downloads images, to show them in the interface.

mod application_assets_url;
mod artwork_lookup;
mod asset_image_url;
mod discord_image_url;
mod parse_application_assets;
mod request_application_assets;
mod shared_artwork_cache;

pub use application_assets_url::application_assets_url;
pub use artwork_lookup::ArtworkLookup;
pub use asset_image_url::asset_image_url;
pub use discord_image_url::discord_image_url;
pub use parse_application_assets::parse_application_assets;
pub use request_application_assets::request_application_assets;
pub use shared_artwork_cache::SharedArtworkCache;
