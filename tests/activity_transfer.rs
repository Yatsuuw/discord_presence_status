//! Tests of the export and import of the activity list.

use std::io::{Cursor, Write};
use std::path::Path;

use discord_presence_status::activity::Activity;
use discord_presence_status::error::AppError;
use discord_presence_status::storage::{
    NewImage, load_activities, local_image_path, read_activity_file, save_activity,
};
use discord_presence_status::transfer::{
    ArchiveEntry, ConflictPolicy, build_activity_archive, classify_archive_entry,
    export_activities, find_import_conflicts, import_activities, parse_activity_archive,
    read_activity_archive, read_archive_entry,
};

mod common;
use common::{sample_activity, write_fake_image};

/// A valid manifest for hand-made archives.
const MANIFEST: &str =
    "format = 1\napplication = \"Discord Presence Status\"\nversion = \"0.0.0\"\n";

/// Builds a ZIP archive containing `files` (path, content).
fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in files {
        archive
            .start_file(*name, zip::write::SimpleFileOptions::default())
            .expect("start file");
        archive.write_all(content).expect("write file");
    }
    archive.finish().expect("finish archive").into_inner()
}

/// TOML text of `activity`.
fn toml_of(activity: &Activity) -> Vec<u8> {
    toml::to_string(activity).expect("serialize").into_bytes()
}

/// Saves activities named `names` (the first one with an image) in `folder`.
fn saved_activities(
    folder: &Path,
    names: &[&str],
) -> Vec<discord_presence_status::storage::StoredActivity> {
    let image = folder.with_file_name("source.png");
    write_fake_image(&image);
    names
        .iter()
        .enumerate()
        .map(|(index, name)| {
            let new_image = (index == 0).then_some(NewImage::File(&image));
            save_activity(folder, sample_activity(name), None, new_image).expect("save")
        })
        .collect()
}

#[test]
fn round_trips_activities_and_images() {
    let root = tempfile::tempdir().expect("temporary folder");
    let source = root.path().join("source");
    let target = root.path().join("target");
    let originals = saved_activities(&source, &["Coding", "Gaming"]);
    let archive = root.path().join("export.zip");

    assert_eq!(export_activities(&originals, &archive).expect("export"), 2);
    let archived = read_activity_archive(&archive).expect("read");
    let report =
        import_activities(&target, &archived, ConflictPolicy::KeepExisting).expect("import");

    assert_eq!(report.added, 2);
    let imported: Vec<_> = load_activities(&target)
        .expect("load")
        .into_iter()
        .map(|result| result.expect("valid"))
        .collect();
    assert_eq!(imported.len(), 2);
    assert_eq!(imported[0].activity.details, originals[0].activity.details);
    let image = local_image_path(&imported[0]).expect("image imported");
    assert_eq!(
        std::fs::read(image).expect("read image"),
        b"\x89PNG fake image"
    );
    assert_eq!(local_image_path(&imported[1]), None);
}

#[test]
fn keeps_or_replaces_activities_whose_name_is_taken() {
    let root = tempfile::tempdir().expect("temporary folder");
    let folder = root.path().join("activities");
    saved_activities(&folder, &["Coding"]);
    let mut changed = sample_activity("Coding");
    changed.details = Some("Imported version".to_owned());
    let archived = parse_activity_archive(&zip_of(&[
        ("manifest.toml", MANIFEST.as_bytes()),
        ("activities/Coding/activity.toml", &toml_of(&changed)),
        (
            "activities/New/activity.toml",
            &toml_of(&sample_activity("New")),
        ),
    ]))
    .expect("parse");

    assert_eq!(find_import_conflicts(&folder, &archived), ["Coding"]);

    let kept = import_activities(&folder, &archived, ConflictPolicy::KeepExisting).expect("import");
    assert_eq!((kept.added, kept.replaced.len(), kept.skipped), (1, 0, 1));
    let current = read_activity_file(&folder.join("Coding")).expect("read");
    assert_eq!(current.details.as_deref(), Some("A description"));

    let replaced = import_activities(&folder, &archived, ConflictPolicy::Replace).expect("import");
    assert_eq!(
        (replaced.added, replaced.replaced.len(), replaced.skipped),
        (0, 2, 0)
    );
    let current = read_activity_file(&folder.join("Coding")).expect("read");
    assert_eq!(current.details.as_deref(), Some("Imported version"));
    assert_eq!(current.local_image, None, "the old image is replaced too");
}

#[test]
fn refuses_files_that_are_not_exports() {
    let not_a_zip = parse_activity_archive(b"hello");
    assert!(matches!(not_a_zip, Err(AppError::InvalidArchive(_))));

    let without_manifest = parse_activity_archive(&zip_of(&[(
        "activities/Coding/activity.toml",
        &toml_of(&sample_activity("Coding")),
    )]));
    assert!(matches!(without_manifest, Err(AppError::InvalidArchive(_))));
}

#[test]
fn refuses_exports_from_a_newer_version() {
    let newer = MANIFEST.replace("format = 1", "format = 99");
    let result = parse_activity_archive(&zip_of(&[("manifest.toml", newer.as_bytes())]));
    assert!(matches!(
        result,
        Err(AppError::UnsupportedArchiveVersion {
            found: 99,
            supported: 1
        })
    ));
}

#[test]
fn refuses_invalid_activities_without_importing_anything() {
    let mut invalid = sample_activity("Broken");
    invalid.application_id = "not a number".to_owned();
    let result = parse_activity_archive(&zip_of(&[
        ("manifest.toml", MANIFEST.as_bytes()),
        (
            "activities/Good/activity.toml",
            &toml_of(&sample_activity("Good")),
        ),
        ("activities/Broken/activity.toml", &toml_of(&invalid)),
    ]));
    assert!(matches!(
        result,
        Err(AppError::ArchivedActivityInvalid { .. })
    ));
}

#[test]
fn ignores_paths_escaping_the_archive() {
    let archived = parse_activity_archive(&zip_of(&[
        ("manifest.toml", MANIFEST.as_bytes()),
        ("../evil/activity.toml", &toml_of(&sample_activity("Evil"))),
        (
            "activities/../../escape/activity.toml",
            &toml_of(&sample_activity("Escape")),
        ),
        (
            "activities/Safe/activity.toml",
            &toml_of(&sample_activity("Safe")),
        ),
    ]))
    .expect("parse");

    let names: Vec<&str> = archived
        .iter()
        .map(|item| item.activity.name.as_str())
        .collect();
    assert_eq!(names, ["Safe"]);
}

#[test]
fn recognises_only_the_export_layout() {
    let classify = |path: &str| classify_archive_entry(Path::new(path));
    assert_eq!(classify("manifest.toml"), Some(ArchiveEntry::Manifest));
    assert_eq!(
        classify("activities/A/activity.toml"),
        Some(ArchiveEntry::ActivityFile {
            folder: "A".to_owned()
        })
    );
    assert_eq!(classify("activities/A/image.exe"), None);
    assert_eq!(classify("activities/A/photo.png"), None);
    assert_eq!(classify("activities/A/deeper/activity.toml"), None);
    assert_eq!(classify("readme.txt"), None);
}

#[test]
fn limits_the_size_of_what_is_read() {
    let content = [0_u8; 100];
    assert_eq!(
        read_archive_entry(&content[..], 100)
            .expect("within the limit")
            .len(),
        100
    );
    assert!(matches!(
        read_archive_entry(&content[..], 99),
        Err(AppError::ArchiveTooLarge { .. })
    ));
}

#[test]
fn writes_a_manifest_in_every_export() {
    let archive = build_activity_archive(&[]).expect("build");
    assert_eq!(parse_activity_archive(&archive).expect("parse").len(), 0);
}
