/// Everything that the shell puts on the screen. For a new one, add it here: then it doesn't compile until `app/show.rs` says where it
/// goes and how it looks, and that's all it needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    Background,
    Bar,
    Dock,
    /// All the cards together.
    Notifications,
    /// The one menu that can be open.
    Menu,
}

impl Thing {
    /// What something is on comes before it: a menu is on one of the others.
    pub const ALL: [Self; 5] = [Self::Background, Self::Bar, Self::Dock, Self::Notifications, Self::Menu];

    /// What the compositor hears that it is.
    pub fn name(self) -> &'static str {
        match self {
            Self::Background => "background",
            Self::Bar => "bar",
            Self::Dock => "dock",
            Self::Notifications => "notifications",
            Self::Menu => "menu",
        }
    }
}
