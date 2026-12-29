use oblio_settings::Theme;

use super::{
    layout::{Layout, PADDING, Row, icon_in, line_in, text_in},
    menus::rows,
};
use crate::{
    action::WhichMenu,
    hand::Press,
    picture::Color,
    surface::{Part, Place, Shape, View},
    text::{Kind, Style, Text},
    theme::{drawn, on_accent, thin_line},
    thing::Thing,
};

/// Which menu is open, if there is one.
#[derive(Default)]
pub struct Menu(Option<Open>);

struct Open {
    layout: Layout,
    /// Its size comes from how wide the text is in this.
    made_for: Style,
    /// The click that opened it. Its top left corner is there.
    by: Press,
}

impl Menu {
    /// Another one that's open makes way.
    pub fn open(&mut self, menu: WhichMenu, by: Press, text: &mut Text) {
        let layout = Layout::new(rows(menu), |words| text.width(words, Kind::Normal));
        self.0 = Some(Open { layout, made_for: text.style().clone(), by });
    }

    pub fn close(&mut self) {
        self.0 = None;
    }

    /// A menu stays only as long as it fits its text, and as long as what it came from is there.
    pub fn stays_if(&mut self, style: &Style, is_there: impl Fn(Thing) -> bool) {
        self.0.take_if(|open| open.made_for != *style || !is_there(open.by.thing));
    }

    pub fn place(&self) -> Option<Place> {
        let Open { layout, by, .. } = self.0.as_ref()?;
        let at = (by.at.0 as i32, by.at.1 as i32);
        Some(Place::Over { thing: by.thing, at, size: (layout.width, layout.height), click: by.number })
    }

    /// The row that you're `on` has the accent colour.
    pub fn view(&self, theme: &Theme, radius: i32, on: Option<usize>, size: (i32, i32)) -> View {
        let parts = self.0.iter().flat_map(|open| open.layout.areas()).map(|(index, row, area)| match row {
            Row::Line => {
                Part { area, shows: vec![(line_in(area), Shape::Fill(thin_line(theme)))], does: None, menu: None }
            }
            Row::Choice { icon, text, does } => {
                let (mut icon_color, mut text_color, mut shows) =
                    (drawn(theme.text_dim), drawn(theme.text), Vec::new());
                if on == Some(index) {
                    // Its corners follow the menu's.
                    let radius = (radius - PADDING).max(0);
                    shows.push((area, Shape::Box { radius, color: drawn(theme.accent), line: Color(0) }));
                    (icon_color, text_color) = (on_accent(theme), on_accent(theme));
                }
                shows.push((icon_in(area), Shape::Icon(icon, icon_color)));
                shows.push((text_in(area), Shape::Text(text.to_owned(), Kind::Normal, text_color)));
                Part { area, shows, does: Some(does), menu: None }
            }
        });
        View {
            size,
            back: Shape::Box { radius, color: drawn(theme.surface), line: thin_line(theme) },
            parts: parts.collect(),
        }
    }
}
