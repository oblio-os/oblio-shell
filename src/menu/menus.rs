use super::layout::Row::{self, Line};
use crate::{
    action::{Action, WhichMenu},
    icon::Icon,
    world::Ask,
};

/// What's in each menu. Add a row to one, and the menu makes room for it.
pub fn rows(menu: WhichMenu) -> &'static [Row] {
    match menu {
        WhichMenu::Desktop => DESKTOP,
    }
}

const DESKTOP: &[Row] = &[
    not_yet(Icon::FOLDER_NEW, "New Folder"),
    not_yet(Icon::FILE_TEXT, "New Text File"),
    not_yet(Icon::FILE_NEW, "New File"),
    Line,
    Row::Choice { icon: Icon::TERMINAL, text: "Terminal", does: Action::Ask(Ask::OpenTerminalOnDesktop) },
    Line,
    not_yet(Icon::WALLPAPER, "Wallpaper"),
    not_yet(Icon::DISPLAY, "Display"),
];

const fn not_yet(icon: Icon, text: &'static str) -> Row {
    Row::Choice { icon, text, does: Action::NotYet(text) }
}
