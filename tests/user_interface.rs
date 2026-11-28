//! End-to-end tests of the user interface, run headless with `egui_kittest`.

use discord_presence_status::storage::{read_activity_file, save_activity};
use discord_presence_status::transfer::ArchivedActivity;
use discord_presence_status::ui::state::{Dialog, PendingImport};
use eframe::egui;
use egui_kittest::kittest::Queryable;

mod common;
use common::interface_harness as harness;

#[test]
fn creates_saves_and_deletes_an_activity() {
    let root = tempfile::tempdir().expect("temporary folder");
    let mut harness = harness(root.path());
    harness.run();

    harness.get_by_label("Show the world what you are up to");
    harness
        .get_all_by_label("+ New activity")
        .next()
        .expect("button")
        .click();
    harness.run();

    let fields = [
        ("Name *", "Rust programming"),
        ("Application ID *", "123456789012345678"),
        ("Description", "Building a desktop app"),
    ];
    for (label, text) in fields {
        let field = harness.get_by_role_and_label(egui::accesskit::Role::TextInput, label);
        field.focus();
        field.type_text(text);
        harness.run();
    }

    harness.get_by_label("Save").click();
    harness.run();

    let folder = root.path().join("user_activity").join("Rust programming");
    let saved = read_activity_file(&folder).expect("activity saved on disk");
    assert_eq!(saved.application_id, "123456789012345678");
    assert_eq!(saved.details.as_deref(), Some("Building a desktop app"));
    harness.get_by_label("\"Rust programming\" saved.");

    harness.get_by_label("Delete the activity").click();
    harness.run();
    harness.get_by_label("Delete this activity?");
    harness.get_by_label("Delete").click();
    harness.run();

    assert!(!folder.exists());
    assert_eq!(
        harness.state().activities.len(),
        0,
        "the list must be empty"
    );
}

#[test]
fn shows_validation_errors_instead_of_saving() {
    let root = tempfile::tempdir().expect("temporary folder");
    let mut harness = harness(root.path());
    harness.run();

    harness
        .get_all_by_label("+ New activity")
        .next()
        .expect("button")
        .click();
    harness.run();
    harness.get_by_label("Save").click();
    harness.run();

    harness.get_by_label("The activity name is required.");
    assert_eq!(
        std::fs::read_dir(root.path().join("user_activity"))
            .expect("list")
            .count(),
        0
    );
}

#[test]
fn switches_to_french_and_remembers_it() {
    let root = tempfile::tempdir().expect("temporary folder");
    {
        let mut harness = harness(root.path());
        harness.run();
        harness.get_by_label("Show the world what you are up to");

        harness.get_by_label("Language").click();
        harness.run();
        harness.get_by_label("Français").click();
        harness.run();

        harness.get_by_label("Montrez au monde ce que vous faites");
    }

    let settings =
        std::fs::read_to_string(root.path().join("settings.toml")).expect("settings saved");
    assert!(settings.contains("language = \"fr\""), "{settings}");

    let mut restarted = harness(root.path());
    restarted.run();
    restarted.get_by_label("Montrez au monde ce que vous faites");
}

#[test]
fn shows_help_under_every_field() {
    let root = tempfile::tempdir().expect("temporary folder");
    let mut harness = harness(root.path());
    harness.run();
    harness
        .get_all_by_label("+ New activity")
        .next()
        .expect("button")
        .click();
    harness.run();

    let texts = discord_presence_status::i18n::ENGLISH;
    for help in [
        texts.help_name,
        texts.help_application_id,
        texts.help_kind,
        texts.help_details,
        texts.help_state,
        texts.help_large_image,
        texts.help_large_text,
        texts.help_local_image,
    ] {
        harness.get_by_role_and_label(egui::accesskit::Role::Label, help);
    }
}

#[test]
fn shows_the_copyright_in_the_about_dialog() {
    let root = tempfile::tempdir().expect("temporary folder");
    let mut harness = harness(root.path());
    harness.run();

    harness.get_by_label("About").click();
    harness.run();
    harness.get_by_label("\u{a9} 2026 Yatsuu. All rights reserved.");
    harness.get_by_label(&format!("Version {}", env!("CARGO_PKG_VERSION")));

    harness.get_by_label("Close").click();
    harness.run();
    assert!(
        harness
            .query_by_label("\u{a9} 2026 Yatsuu. All rights reserved.")
            .is_none()
    );
}

#[test]
fn shows_the_copyright_in_french() {
    let root = tempfile::tempdir().expect("temporary folder");
    std::fs::write(root.path().join("settings.toml"), "language = \"fr\"\n").expect("write");
    let mut harness = harness(root.path());
    harness.run();

    harness.get_by_label("À propos").click();
    harness.run();
    harness.get_by_label("\u{a9} 2026 Yatsuu. Tous droits réservés.");
}

#[test]
fn asks_before_replacing_imported_activities() {
    let root = tempfile::tempdir().expect("temporary folder");
    let activities = root.path().join("user_activity");
    save_activity(&activities, common::sample_activity("Coding"), None, None).expect("save");
    let mut imported = common::sample_activity("Coding");
    imported.details = Some("Imported version".to_owned());

    let mut harness = harness(root.path());
    harness.run();
    harness.state_mut().pending_import = Some(PendingImport {
        activities: vec![ArchivedActivity {
            activity: imported,
            image: None,
        }],
        conflicts: vec!["Coding".to_owned()],
    });
    harness.state_mut().dialog = Some(Dialog::ImportConflicts);
    harness.run();

    harness.get_by_label("Some activities already exist");
    harness.get_by_label("Replace mine").click();
    harness.run();

    let saved = read_activity_file(&activities.join("Coding")).expect("read");
    assert_eq!(saved.details.as_deref(), Some("Imported version"));
    harness.get_by_label("Import finished: 0 added, 1 replaced, 0 kept unchanged.");
}

#[test]
fn offers_start_stop_and_delete_on_right_click() {
    let root = tempfile::tempdir().expect("temporary folder");
    let activities = root.path().join("user_activity");
    save_activity(&activities, common::sample_activity("Coding"), None, None).expect("save");
    let mut harness = harness(root.path());
    harness.run();

    harness
        .get_by_role_and_label(egui::accesskit::Role::Button, "Coding")
        .click_secondary();
    harness.run();
    harness.get_by_label("Start the activity");
    harness.get_by_label("Stop the activity");
    harness.get_by_label("Delete the activity").click();
    harness.run();

    harness.get_by_label("Delete this activity?");
    assert_eq!(harness.state().dialog, Some(Dialog::DeleteConfirmation));
    assert!(harness.state().draft.is_some(), "the activity is opened");
}

#[test]
fn goes_back_home() {
    let root = tempfile::tempdir().expect("temporary folder");
    let mut harness = harness(root.path());
    harness.run();
    harness
        .get_all_by_label("+ New activity")
        .next()
        .expect("button")
        .click();
    harness.run();
    harness.get_by_label("New activity");

    harness.get_by_label("Home").click();
    harness.run();

    assert!(harness.state().draft.is_none());
    harness.get_by_label("Show the world what you are up to");
}
