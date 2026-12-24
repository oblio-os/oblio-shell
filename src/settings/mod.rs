//! ~/.config/oblio/desktop-settings.toml. The compositor makes this file and keeps it up to date. The shell only reads it.

mod settings;
mod table;
mod watch;

pub use settings::{Edge, PanelSettings, Settings};
pub use watch::{News, watch};
