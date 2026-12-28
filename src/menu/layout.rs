use crate::{action::Action, icon::Icon, picture::Area};

/// One row of a menu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Row {
    /// Something you can choose.
    Choice { icon: Icon, text: &'static str, does: Action },
    /// Between two groups of choices.
    Line,
}

/// From the menu's edge to its rows.
pub const PADDING: i32 = 6;
const CHOICE_HEIGHT: i32 = 36;
const LINE_HEIGHT: i32 = 9;
/// From the row's edge to its icon, from there to its text, and from there to the other edge.
const GAP: i32 = 12;
const ICON: i32 = 16;

/// Where everything in a menu goes. It's as big as its rows need.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub rows: &'static [Row],
    pub width: i32,
    pub height: i32,
}

impl Layout {
    /// `text_width` measures a text.
    pub fn new(rows: &'static [Row], text_width: impl FnMut(&str) -> i32) -> Self {
        let texts = rows.iter().filter_map(|row| if let Row::Choice { text, .. } = row { Some(*text) } else { None });
        let widest = texts.map(text_width).max().unwrap_or(0);
        let width = 2 * PADDING + 3 * GAP + ICON + widest;
        Self { rows, width, height: 2 * PADDING + rows.iter().map(|row| row.height()).sum::<i32>() }
    }

    pub fn areas(&self) -> impl Iterator<Item = (usize, Row, Area)> {
        let width = self.width - 2 * PADDING;
        self.rows.iter().enumerate().scan(PADDING, move |next, (index, row)| {
            let area = Area { x: PADDING, y: *next, width, height: row.height() };
            *next += area.height;
            Some((index, *row, area))
        })
    }
}

impl Row {
    fn height(self) -> i32 {
        match self {
            Self::Choice { .. } => CHOICE_HEIGHT,
            Self::Line => LINE_HEIGHT,
        }
    }
}

pub fn icon_in(row: Area) -> Area {
    Area { x: row.x + GAP, y: row.y + (row.height - ICON) / 2, width: ICON, height: ICON }
}

pub fn text_in(row: Area) -> Area {
    let before = 2 * GAP + ICON;
    Area { x: row.x + before, width: row.width - before - GAP, ..row }
}

/// A thin line in the middle of its row.
pub fn line_in(row: Area) -> Area {
    Area { x: row.x + GAP, y: row.y + row.height / 2, width: row.width - 2 * GAP, height: 1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn choice(text: &'static str) -> Row {
        Row::Choice { icon: Icon::TERMINAL, text, does: Action::CloseMenu }
    }
    const ROWS: &[Row] = &[choice("a"), Row::Line, choice("much longer"), choice("b")];

    fn layout(rows: &'static [Row]) -> Layout {
        Layout::new(rows, |text| text.len() as i32 * 10)
    }

    #[test]
    fn a_menu_is_as_big_as_its_rows_need() {
        let (small, big) = (layout(&ROWS[..1]), layout(ROWS));
        assert_eq!((big.width - small.width, big.height - small.height), (100, 2 * CHOICE_HEIGHT + LINE_HEIGHT));
        // The longest text fits exactly, and the last row ends where the padding starts.
        let (_, _, last) = big.areas().last().unwrap();
        assert_eq!((text_in(last).width, last.y + last.height), (110, big.height - PADDING));
    }
}
