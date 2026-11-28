//! Discord Presence Status — core library.
//!
//! The executable (`src/main.rs`) is only a thin entry point: every feature
//! lives in one of the modules below so that it can be read, tested and
//! maintained on its own.
//!
//! | Module       | Responsibility                                            |
//! |--------------|-----------------------------------------------------------|
//! | [`activity`] | The activity model and its validation rules.              |
//! | [`artwork`]  | The images Discord shows (addresses and asset keys).      |
//! | [`constants`]| Application-wide constant values.                         |
//! | [`error`]    | The single error type shared by the whole application.    |
//! | [`i18n`]     | Translation of every text of the interface.               |
//! | [`launch`]   | Launch modes and the restart in the background.          |
//! | [`paths`]    | Where the application and its data live on disk.          |
//! | [`storage`]  | Reading and writing activities in `user_activity/`.       |
//! | [`transfer`] | Export and import of the activity list (ZIP archives).    |
//! | [`presence`] | The background worker talking to the Discord client.      |
//! | [`settings`] | User preferences kept between launches (language).        |
//! | [`ui`]       | The desktop user interface.                               |

pub mod activity;
pub mod artwork;
pub mod constants;
pub mod error;
pub mod i18n;
pub mod launch;
pub mod paths;
pub mod presence;
pub mod settings;
pub mod storage;
pub mod transfer;
pub mod ui;
