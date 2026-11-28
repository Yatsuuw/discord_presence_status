# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and the project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.5.1] - 2026-11-28

### Added

- Right-click menu on the activities of the list: start, stop or delete the
  activity.
- A "Home" button in the header to come back to the welcome screen.
- The preview and the activity cards show the Discord image: a `https://`
  address, or an image uploaded in the Developer Portal (fetched from
  Discord's public API using its key).

### Changed

- The editor buttons are named like the menu entries: "Start the activity",
  "Stop the activity" and "Delete the activity".
- Texts of the interface can no longer be selected by mistake, and the cursor
  becomes a hand over the activity cards.

### Fixed

- The links of the "About" dialog and of the editor did not open the browser.

## [0.5.0] - 2026-11-28

### Added

- **Export and import** of the activity list: "Export..." saves every
  activity and its image in one `.zip` file; "Import..." adds them back and
  asks before replacing activities with the same name. Imported files are
  checked (format version, sizes, paths, validity) before anything is written.
- A live **preview** of the Discord card, updated while typing.
- A getting-started guide in three steps on the home screen.

### Changed

- Redesigned, more spacious interface: cards grouping the fields, help text
  always visible under each field, activity cards with picture and status,
  pinned action bar, larger controls (at least 32 px) and text (15 pt).
- Light and dark modes following the Windows setting, with contrasts of at
  least 4.5:1 for text; Segoe UI is used when available.
- Internal refactoring removing duplicated code (shared storage, button,
  field and dialog building blocks, workflow steps and test helpers).

### Fixed

- The local image of an activity was not displayed on Windows (wrong
  `file://` address); it now shows in the list, the editor and the preview.

## [0.4.1] - 2026-11-23

### Fixed

- Windows Alt codes work in text fields (for example Alt+144 or Alt+0201 to
  type É): the keypad digits are no longer inserted and the composed
  character is typed. AltGr characters such as @ are unaffected.

### Changed

- The license gives an e-mail address to contact the author.

## [0.4.0] - 2026-11-23

### Changed

- Behind the tray icon, the application now uses about 2 MB of memory instead
  of about 60 MB: the window is closed for real and the displayed activity is
  handed over, with its timer, to a lightweight background process that never
  uses the graphics card. The window reopens from the tray icon as before.

## [0.3.0] - 2026-11-23

### Added

- The interface is available in English (default) and French. The language is
  chosen at the top right of the window and remembered in `settings.toml`.
- A "(?)" help icon next to every field explains what to enter, with examples.
- Tooltips on every button.
- An "About" dialog, opened from the footer, shows the version, the copyright
  notice and a summary of the license.

### Changed

- Error messages, Discord statuses and the tray menu follow the interface language.
- The uninstaller also offers to delete the preferences file.
- **License**: starting with this version, the software is proprietary
  (all rights reserved by Yatsuu). The source code stays public and proposed
  changes are welcome; see `LICENSE`. Versions 0.1.0 and 0.2.0 remain
  available under the MIT License.

## [0.2.0] - 2026-11-22

### Added

- System tray icon with a menu to show the window, start a saved activity,
  stop the displayed activity and quit.
- While an activity is displayed, closing or minimising the window hides it
  to the system tray so the Discord presence keeps running.

## [0.1.0] - 2026-11-22

### Added

- Desktop application to create, edit and delete custom Discord activities.
- Activities stored in `user_activity/<name>/activity.toml` with an optional local image.
- Discord Rich Presence with name, description, second line, image, tooltip,
  activity type and elapsed timer.
- Automatic reconnection when Discord starts or restarts.
- Windows installer supporting per-user and machine-wide installation, and a portable archive.
- Continuous integration and automated, attested GitHub releases.

[Unreleased]: https://github.com/Yatsuuw/discord_presence_status/compare/v0.5.1...HEAD
[0.5.1]: https://github.com/Yatsuuw/discord_presence_status/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/Yatsuuw/discord_presence_status/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/Yatsuuw/discord_presence_status/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/Yatsuuw/discord_presence_status/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/Yatsuuw/discord_presence_status/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/Yatsuuw/discord_presence_status/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/Yatsuuw/discord_presence_status/releases/tag/v0.1.0
