/// What there is on the desktop. The compositor says so and decides it: we only show it, and never work out for ourselves what
/// happened. Until it has said something, there's nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct World {
    /// How many desktops there are. They're called 1, 2, 3 and so on.
    pub desktops: u32,
    /// The one that you see.
    pub on_screen: u32,
    /// Are new windows tiled there? Otherwise they float.
    pub tiles_new_windows: bool,
    /// What's wrong in the settings file, one on each line.
    pub mistakes: String,
}

impl World {
    /// Did you switch the mode, since the compositor said this? Not when you went to another desktop that has another one.
    pub fn has_another_mode_than(&self, before: &Self) -> bool {
        self.on_screen == before.on_screen && self.tiles_new_windows != before.tiles_new_windows
    }
}

/// What we can ask of the compositor. When it does that, we hear it like everything else.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ask {
    /// Show this desktop.
    GoTo(u32),
    /// Open the terminal that you chose, in the folder of the desktop. We never start an app ourselves: it would be a part of us, and end when we do.
    OpenTerminalOnDesktop,
}
