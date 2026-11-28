# Discord Presence Status

[![CI](https://github.com/Yatsuuw/discord_presence_status/actions/workflows/ci.yml/badge.svg)](https://github.com/Yatsuuw/discord_presence_status/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/Yatsuuw/discord_presence_status?include_prereleases)](https://github.com/Yatsuuw/discord_presence_status/releases)
[![License: proprietary](https://img.shields.io/badge/license-proprietary-lightgrey.svg)](LICENSE)

A very lightweight Windows application to show **your own custom activity** on your
Discord profile — with a name, a description, an image and Discord's elapsed timer.

![Screenshot of the application](docs/images/screenshot.png)

## Features

- **Your own activities** — create as many as you like, each with a name, a
  description, a second line, an image and an activity type
  (Playing, Listening to, Watching, Competing in).
- **Discord timer** — the "elapsed" counter starts when you start an activity
  and keeps running while you edit it.
- **Stored locally** — every activity lives in its own folder,
  `user_activity/<name>/activity.toml`, next to its optional image. Your
  activities are only sent to the Discord app running on your computer; the
  window just downloads the Discord image of your activities to show it.
- **Resilient** — start Discord after the application, or restart it: the
  activity comes back automatically.
- **Runs in the system tray** — while an activity is displayed, closing the
  window hides it to the notification area; start, stop or quit from the tray
  icon menu.
- **Export and import** — save all your activities and their images in a
  single `.zip` file, and bring them back on any computer.
- **Clear and accessible** — a modern interface with light and dark modes,
  help under every field, a live preview of the Discord card, large controls
  and readable contrast.
- **English and French** — switch the language at any time; your choice is
  remembered.
- **Light** — a single ~5 MB native executable, no runtime to install; about
  2 MB of memory while it runs behind the tray icon.
- **Installed like a real application** — for your account only (no
  administrator rights) or for every user of the computer.

## Installation

Download the latest version from the
[Releases page](https://github.com/Yatsuuw/discord_presence_status/releases):

| File | When to use it |
|------|----------------|
| `DiscordPresenceStatus-<version>-setup-x64.exe` | Recommended. The installer asks whether to install for you only or for all users. |
| `DiscordPresenceStatus-<version>-portable-x64.zip` | No installation: unzip anywhere and run. |

See [docs/INSTALLATION.md](docs/INSTALLATION.md) for details, silent
installation and how to verify your download.

> **Windows SmartScreen** may warn that the application is from an unknown
> publisher, because the executable is not code-signed. Choose *More info* →
> *Run anyway*. You can verify that a file really comes from this repository
> with its [build attestation](docs/INSTALLATION.md#verifying-a-download).

## Quick start

1. Create an application in the
   [Discord Developer Portal](https://discord.com/developers/applications)
   and copy its **Application ID**.
2. Open Discord Presence Status, click **+ New activity**, fill in the name,
   the Application ID and the description.
3. Click **Start the activity**. Your profile now shows it.

The full walkthrough, including how to add images, is in the
[user guide](docs/USER_GUIDE.md).

## Building from source

Requirements: [Rust](https://rustup.rs) 1.95 or newer and the
*Desktop development with C++* workload of Visual Studio Build Tools.

```powershell
git clone https://github.com/Yatsuuw/discord_presence_status.git
cd discord_presence_status
cargo run --release
```

To build the installer as well, install [Inno Setup 6](https://jrsoftware.org/isinfo.php) and run:

```powershell
cargo build --release
./scripts/build-installer.ps1
```

## Documentation

| Document | Content |
|----------|---------|
| [User guide](docs/USER_GUIDE.md) | Creating a Discord application and your activities. |
| [Installation](docs/INSTALLATION.md) | Installation modes, data location, uninstallation. |
| [Architecture](docs/ARCHITECTURE.md) | How the code is organised, for contributors. |
| [Releasing](docs/RELEASING.md) | How a new version is published. |
| [GitHub setup](docs/GITHUB_SETUP.md) | Recommended settings for this public repository. |
| [Contributing](CONTRIBUTING.md) | How to propose a change. |
| [Security](SECURITY.md) | How to report a vulnerability. |

## License

Copyright (c) 2026 Yatsuu. All rights reserved.

This software is **proprietary**: its source code is public so you can read
it and suggest improvements, but copying, modifying or redistributing it
requires the author's permission. You may use the official releases for your
personal use, and you are welcome to propose changes through issues and pull
requests. See [LICENSE](LICENSE) for the exact terms.

Versions 0.1.0 and 0.2.0 were published under the MIT License.

This project is not affiliated with or endorsed by Discord Inc.
