//! Definition of [`ArtworkLookup`], the images known for one application.

use std::collections::HashMap;

/// What is known about the images of one Discord application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArtworkLookup {
    /// The list is being downloaded.
    Loading,
    /// The images of the application: asset key → asset identifier.
    Ready(HashMap<String, String>),
    /// The list could not be obtained (offline, unknown application…).
    Unavailable,
}
