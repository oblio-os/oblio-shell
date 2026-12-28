use crate::{
    action::WhichMenu,
    picture::Area,
    surface::{Part, Place, Shape, View},
    theme::Theme,
};

/// One colour behind everything, over the whole screen, with a menu.
pub const PLACE: Place = Place::Behind;

pub fn view(theme: &Theme, size: (i32, i32)) -> View {
    let all = Area { x: 0, y: 0, width: size.0, height: size.1 };
    let part = Part { area: all, shows: Vec::new(), does: None, menu: Some(WhichMenu::Desktop) };
    View { size, back: Shape::Fill(theme.background), parts: vec![part] }
}
