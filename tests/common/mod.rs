//! Helpers shared by the integration tests.
//!
//! Each test file is compiled as its own crate and includes this module with
//! `mod common;`, using only the helpers it needs.

// Every test crate uses a different subset of these helpers.
#![allow(dead_code)]

use std::path::Path;
use std::sync::mpsc;

use discord_presence_status::activity::Activity;
use discord_presence_status::presence::{PresenceCommand, PresenceHandle};
use discord_presence_status::ui::build_presence_app;
use discord_presence_status::ui::state::PresenceApp;
use eframe::egui;
use egui_kittest::Harness;

/// A Discord application ID with a valid format.
pub const APPLICATION_ID: &str = "123456789012345678";

/// Returns a valid activity named `name`, with a description.
pub fn sample_activity(name: &str) -> Activity {
    Activity {
        name: name.to_owned(),
        application_id: APPLICATION_ID.to_owned(),
        details: Some("A description".to_owned()),
        ..Activity::default()
    }
}

/// Writes a small file with a PNG signature at `path`.
pub fn write_fake_image(path: &Path) {
    std::fs::write(path, b"\x89PNG fake image").expect("write test image");
}

/// Builds the application on the data folder `root` with its presence worker
/// replaced by a channel, so the tests never talk to Discord.
pub fn app_with_fake_worker(
    context: &egui::Context,
    root: &Path,
) -> (PresenceApp, mpsc::Receiver<PresenceCommand>) {
    let mut app = build_presence_app(Some(context), root).expect("build the app");
    let (commands, received) = mpsc::channel();
    let (_statuses_sender, statuses) = mpsc::channel();
    app.presence = PresenceHandle {
        commands,
        statuses,
        thread: None,
    };
    (app, received)
}

/// Runs the real interface, without a window, on the data folder `root`.
pub fn interface_harness(root: &Path) -> Harness<'static, PresenceApp> {
    let root = root.to_path_buf();
    Harness::builder()
        .with_size([1100.0, 760.0])
        .build_eframe(move |creation_context| {
            build_presence_app(Some(&creation_context.egui_ctx), &root).expect("build the app")
        })
}
