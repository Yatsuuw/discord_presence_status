//! Tests of the resolution of the images Discord displays.

use std::collections::HashMap;
use std::path::PathBuf;

use discord_presence_status::artwork::{
    ArtworkLookup, SharedArtworkCache, discord_image_url, parse_application_assets,
};
use discord_presence_status::storage::StoredActivity;
use discord_presence_status::ui::state::ActivityDraft;
use discord_presence_status::ui::views::{card_image_uri, preview_image_uri};

mod common;
use common::{APPLICATION_ID, sample_activity};

/// A cache where the application of the sample activities has one image.
fn cache_with_logo() -> SharedArtworkCache {
    let assets = HashMap::from([("rust_logo".to_owned(), "42".to_owned())]);
    let cache = SharedArtworkCache::default();
    cache
        .lock()
        .expect("lock")
        .insert(APPLICATION_ID.to_owned(), ArtworkLookup::Ready(assets));
    cache
}

/// A stored activity whose Discord image is `reference`.
fn stored_with_image(reference: &str) -> StoredActivity {
    let mut activity = sample_activity("Coding");
    activity.large_image = Some(reference.to_owned());
    StoredActivity {
        folder: PathBuf::from("user_activity/Coding"),
        activity,
    }
}

#[test]
fn reads_the_image_list_returned_by_discord() {
    let json = br#"[{"id": "42", "type": 1, "name": "rust_logo"}, {"id": "7", "type": 1, "name": "ferris"}]"#;
    let assets = parse_application_assets(json).expect("valid list");
    assert_eq!(assets.get("rust_logo").map(String::as_str), Some("42"));
    assert_eq!(assets.len(), 2);

    let error = br#"{"message": "Unknown Application", "code": 10002}"#;
    assert_eq!(parse_application_assets(error), None);
}

#[test]
fn uses_web_addresses_as_they_are() {
    let stored = stored_with_image("https://example.com/logo.png");
    let url = discord_image_url(&stored.activity, &SharedArtworkCache::default());
    assert_eq!(url.as_deref(), Some("https://example.com/logo.png"));
}

#[test]
fn turns_known_asset_keys_into_addresses() {
    let cache = cache_with_logo();
    let known = discord_image_url(&stored_with_image("rust_logo").activity, &cache);
    assert_eq!(
        known.as_deref(),
        Some("https://cdn.discordapp.com/app-assets/123456789012345678/42.png")
    );
    assert_eq!(
        discord_image_url(&stored_with_image("unknown").activity, &cache),
        None
    );
    let not_downloaded = SharedArtworkCache::default();
    assert_eq!(
        discord_image_url(&stored_with_image("rust_logo").activity, &not_downloaded),
        None
    );
}

#[test]
fn shows_the_discord_image_in_the_preview_and_cards() {
    let cache = cache_with_logo();
    let stored = stored_with_image("rust_logo");
    let draft = ActivityDraft {
        preview_image: Some(PathBuf::from(r"C:\pictures\mine.png")),
        ..ActivityDraft::default()
    };
    let discord = "https://cdn.discordapp.com/app-assets/123456789012345678/42.png";

    // The preview shows what Discord shows, before the local image.
    assert_eq!(
        preview_image_uri(&draft, Some(&stored), &cache).as_deref(),
        Some(discord)
    );
    // Without a Discord image, the local image stands in.
    let local = preview_image_uri(&draft, None, &cache).expect("local image");
    assert!(local.starts_with("file://") && local.ends_with("mine.png"));
    // A card without local image shows the Discord image.
    assert_eq!(card_image_uri(&stored, &cache).as_deref(), Some(discord));
}
