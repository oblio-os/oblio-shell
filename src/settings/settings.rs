use std::{env, error::Error, fs, io, path::PathBuf};

use toml_edit::{DocumentMut, Item, TomlError};

use super::table::Table;
use crate::{motion::Animations, surface::Edge, theme::Theme};

/// What the shell uses of the file.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Whether anything on the screen moves.
    pub animations: Animations,
    pub theme: Theme,
    pub menu: MenuSettings,
    pub bar: PanelSettings,
    pub dock: PanelSettings,
}

/// How every menu looks.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuSettings {
    pub corner_radius: i32,
}

/// Where the bar or the dock is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanelSettings {
    pub show: bool,
    pub edge: Edge,
    /// How thick it is. It's always as long as its edge.
    pub size: i32,
}

fn edge(item: &Item) -> Option<Edge> {
    match item.as_str()? {
        "top" => Some(Edge::Top),
        "bottom" => Some(Edge::Bottom),
        "left" => Some(Edge::Left),
        "right" => Some(Edge::Right),
        _ => None,
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            animations: Animations::default(),
            theme: Theme::default(),
            menu: MenuSettings { corner_radius: 22 },
            bar: PanelSettings { show: true, edge: Edge::Top, size: 35 },
            dock: PanelSettings { show: true, edge: Edge::Bottom, size: 52 },
        }
    }
}

impl Settings {
    /// Read the file. With a mistake in it, or without a file, everything stays as it is `now`.
    pub fn read(now: &Self) -> Result<Self, Box<dyn Error>> {
        let path = path()?;
        match fs::read_to_string(&path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(now.clone()),
            text => Self::from_text(&text?, now)
                .map_err(|error| format!("{} has a mistake:\n{error}", path.display()).into()),
        }
    }

    /// Something that isn't in the file gets its default. A value that makes no sense changes nothing.
    fn from_text(text: &str, now: &Self) -> Result<Self, TomlError> {
        let file: DocumentMut = text.parse()?;
        let table = |name| Table::new(name, file.get(name));
        let (theme, menu, default) = (table("theme"), table("menu"), Self::default());

        let on_or_off = |item: &Item| item.as_bool().map(Animations);
        let animations = table("general").value("animations", on_or_off, default.animations, now.animations);

        let (new, old) = (default.theme, &now.theme);
        let theme = Theme {
            accent: theme.color("accent", new.accent, old.accent),
            background: theme.color("background", new.background, old.background),
            surface: theme.color("surface", new.surface, old.surface),
            text: theme.color("text", new.text, old.text),
            text_dim: theme.color("text_dim", new.text_dim, old.text_dim),
            font: theme.text("font", new.font, &old.font),
            text_size: theme.number("text_size", 8..=20, new.text_size, old.text_size),
        };
        let (new, old) = (default.menu, &now.menu);
        let menu =
            MenuSettings { corner_radius: menu.number("corner_radius", 0..=30, new.corner_radius, old.corner_radius) };
        let panel = |name, sizes, new: PanelSettings, old: PanelSettings| {
            let panel = table(name);
            PanelSettings {
                show: panel.value("show", Item::as_bool, new.show, old.show),
                edge: panel.value("edge", edge, new.edge, old.edge),
                size: panel.number("size", sizes, new.size, old.size),
            }
        };
        let (bar, dock) = (panel("bar", 24..=56, default.bar, now.bar), panel("dock", 40..=96, default.dock, now.dock));
        Ok(Self { animations, theme, menu, bar, dock })
    }
}

pub(super) fn path() -> Result<PathBuf, Box<dyn Error>> {
    let set = |name| env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from);
    let settings = set("XDG_CONFIG_HOME").or_else(|| Some(set("HOME")?.join(".config")));
    Ok(settings.ok_or("there's no home folder")?.join("oblio/desktop-settings.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::picture::Color;

    #[test]
    fn what_isnt_in_the_file_gets_its_default() {
        let mut now = Settings::default();
        now.menu.corner_radius = 3;
        now.theme.text_size = 19;
        now.animations = Animations(false);
        assert_eq!(Settings::from_text("[windows]\nborder_width = 2", &now).unwrap(), Settings::default());
    }

    /// The compositor has the file that a new person gets. Both should have the same defaults.
    #[test]
    fn our_defaults_are_the_ones_in_the_file() {
        let file = "../oblio-compositor/crates/oblio-compositor/src/settings/default.toml";
        let text = fs::read_to_string(file).expect("the compositor has to be in the folder next to this one");
        let mut other = Settings::default();
        (other.theme.text_size, other.menu.corner_radius) = (19, 3);
        (other.bar, other.dock) = (other.dock, other.bar);
        other.animations = Animations(false);
        assert_eq!(Settings::from_text(&text, &other).unwrap(), Settings::default());
    }

    #[test]
    fn a_value_that_makes_no_sense_stays_as_it_was_and_the_rest_still_counts() {
        let mut now = Settings::default();
        now.theme.accent = Color(0xFF3366FF);
        now.theme.font = String::from("Noto Sans");
        let text =
            "[theme]\naccent = \"blue\"\nsurface = \"#ffffff\"\nfont = 3\ntext_size = 900\n[menu]\ncorner_radius = -4";
        let new = Settings::from_text(text, &now).unwrap();
        assert_eq!((new.theme.accent, new.theme.surface), (now.theme.accent, Color(0xFFFFFFFF)));
        assert_eq!((new.theme.font, new.theme.text_size, new.menu.corner_radius), (now.theme.font.clone(), 20, 0));
        let text = "[bar]\nedge = \"middle\"\nsize = 9000\n[dock]\nshow = false\nedge = \"left\"";
        let new = Settings::from_text(text, &now).unwrap();
        assert_eq!(new.bar, PanelSettings { show: true, edge: Edge::Top, size: 56 });
        assert_eq!(new.dock, PanelSettings { show: false, edge: Edge::Left, size: 52 });
        now.animations = Animations(false);
        let animations = |text| Settings::from_text(text, &now).unwrap().animations.0;
        assert_eq!(
            ["[general]\nanimations = \"yes\"", "[general]\nanimations = true", ""].map(animations),
            [false, true, true]
        );
        assert!(Settings::from_text("[theme", &now).is_err());
    }
}
