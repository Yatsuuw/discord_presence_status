//! Definition of [`SharedArtworkCache`].

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::artwork::ArtworkLookup;

/// The images known per Discord application ID, shared between the window
/// and the download threads.
pub type SharedArtworkCache = Arc<Mutex<HashMap<String, ArtworkLookup>>>;
