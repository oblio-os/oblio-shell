use crate::{icon::Icon, picture::Area};

/// One row of a menu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Row {
    /// Something you can choose.
    Choice { icon: Icon, text: &'static str },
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

    /// The choice here, if there is one.
    pub fn choice_at(&self, x: f64, y: f64) -> Option<usize> {
        let mut choices = self.areas().filter(|(_, row, _)| *row != Row::Line);
        choices.find(|(_, _, area)| area.contains(x, y)).map(|(index, ..)| index)
    }

    /// The next choice below this one, or above it. After the last one comes the first.
    pub fn next(&self, from: Option<usize>, down: bool) -> Option<usize> {
        let count = self.rows.len();
        let step = if down { 1 } else { count.checked_sub(1)? };
        let start = from.unwrap_or(if down { count.checked_sub(1)? } else { 0 });
        (1..=count).map(|steps| (start + steps * step) % count).find(|index| self.rows[*index] != Row::Line)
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
        Row::Choice { icon: Icon::TERMINAL, text }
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

    #[test]
    fn the_mouse_finds_choices_and_nothing_on_a_line_or_at_the_edge() {
        let layout = layout(ROWS);
        let found: Vec<_> =
            layout.areas().map(|(_, _, area)| layout.choice_at(50.0, f64::from(area.y) + 2.0)).collect();
        assert_eq!(found, [Some(0), None, Some(2), Some(3)]);
        assert_eq!((layout.choice_at(2.0, 20.0), layout.choice_at(50.0, 3.0)), (None, None));
    }

    #[test]
    fn the_arrow_keys_skip_lines_and_go_around() {
        let layout = layout(ROWS);
        assert_eq!((layout.next(None, true), layout.next(None, false)), (Some(0), Some(3)));
        assert_eq!((layout.next(Some(0), true), layout.next(Some(2), false)), (Some(2), Some(0)));
        assert_eq!((layout.next(Some(3), true), layout.next(Some(0), false)), (Some(0), Some(3)));
        assert_eq!((self::layout(&[]).next(None, true), self::layout(&[Row::Line]).next(None, false)), (None, None));
    }
}
