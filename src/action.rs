use crate::{thing::Thing, world::Ask};

/// Everything that you can ask of the shell, with a click or a key. It goes through one door: `app/act.rs`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    /// Where you clicked.
    OpenMenu(WhichMenu),
    CloseMenu,
    /// Go to the next thing that you can choose, or the one before it.
    Next {
        on: Thing,
        down: bool,
    },
    /// Do what you're on.
    Choose(Thing),
    /// It's for the compositor.
    Ask(Ask),
    /// The button in the corner of a notification.
    CloseNote(WhichNote),
    /// A click on the notification itself, or on one of its own buttons.
    OpenNote(WhichNote),
    ChooseOnNote(WhichNote, usize),
    /// It has a place already, and does nothing yet.
    NotYet(&'static str),
}

/// What's in them is in `menu/menus.rs`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WhichMenu {
    /// The one of the background.
    Desktop,
}

/// Every notification has its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WhichNote {
    /// What's wrong in the settings file.
    Settings,
    /// You switched the mode of a desktop.
    Mode,
    /// From an app, with the number that we gave it.
    App(u32),
}
