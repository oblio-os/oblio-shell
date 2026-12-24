use crate::{
    icon::Icon,
    menu::Row::{self, Choice, Line},
};

/// The menu you get by right-clicking the background. Add a row here, and the menu makes room for it.
pub const DESKTOP_MENU: &[Row] = &[
    Choice { icon: Icon::FOLDER_NEW, text: "New Folder" },
    Choice { icon: Icon::FILE_TEXT, text: "New Text File" },
    Choice { icon: Icon::FILE_NEW, text: "New File" },
    Line,
    Choice { icon: Icon::TERMINAL, text: "Terminal" },
    Line,
    Choice { icon: Icon::WALLPAPER, text: "Wallpaper" },
    Choice { icon: Icon::DISPLAY, text: "Display" },
];
