use oblio_settings::Theme;

use super::note::{Choice, Lifetime, Note, Sign};
use crate::{
    action::{Action, WhichNote},
    icon::Icon,
    picture::{Area, Image},
    surface::{Part, Shape},
    text::{Kind, Style, Text},
    theme::{card, danger, drawn, hover, thin_line},
};

pub const WIDTH: i32 = 372;
/// From the card's edge to what's in it.
const ASIDE: i32 = 14;
const ABOVE: i32 = 12;
/// Between its rows: who and when, the text, and the buttons.
const GAP: i32 = 6;
const TOP_ROW: i32 = 18;
const SIGN: i32 = 16;
const CLOSE: i32 = 22;
/// How big the picture is, and how far from the text.
pub const PICTURE: i32 = 48;
pub const PICTURE_RADIUS: i32 = 10;
const NEXT_TO: i32 = 12;
const BUTTON: i32 = 30;
const IN_BUTTON: i32 = 16;
const TITLE_LINES: usize = 2;
/// The line with the time that's left.
const TIME: i32 = 3;
const UNDER_TIME: i32 = 5;

/// Where everything on a card goes.
#[derive(Debug, Default)]
pub struct Card {
    pub height: i32,
    /// It's made for this. Something else, and it has to be made again.
    made_for: Option<(Style, String)>,
    from: String,
    texts: Vec<(Area, String, Kind)>,
    picture: Option<(Area, Image)>,
    buttons: Vec<(Area, Choice)>,
}

/// What's different every moment.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    /// Where the card starts, and how much of its height is there.
    pub y: i32,
    pub height: i32,
    /// From 0 to 1.
    pub solid: f32,
    /// What's left of its time, from 1 to 0, if it has any.
    pub time: Option<f32>,
    /// You can't click one that's going.
    pub is_going: bool,
}

impl Card {
    /// Make room for all of this. `age` is like "5 min ago".
    pub fn fit(&mut self, note: &Note, age: &str, text: &mut Text) {
        if self.made_for.as_ref().is_some_and(|(style, before)| style == text.style() && before == age) {
            return;
        }
        *self = Self::new(note, age, text);
    }

    fn new(note: &Note, age: &str, text: &mut Text) -> Self {
        let style = text.style().clone();
        let inside = WIDTH - 2 * ASIDE;
        let sign = if note.icon.is_some() { SIGN + 8 } else { 0 };
        let from = super::wrap::cut(&format!("{}  ·  {age}", note.app), inside - sign - CLOSE - 8, |words| {
            text.width(words, Kind::Tiny)
        });

        let top = ABOVE + TOP_ROW + GAP;
        let beside = if note.picture.is_some() { PICTURE + NEXT_TO } else { 0 };
        let (mut y, mut texts) = (top, Vec::new());
        for (words, most, kind) in
            [(&note.title, TITLE_LINES, Kind::Strong), (&note.body, note.most_lines, Kind::Small)]
        {
            if y > top {
                y += 3;
            }
            let line = text.line_height(kind);
            for words in super::wrap::wrap(words, inside - beside, most, |words| text.width(words, kind)) {
                texts.push((Area { x: ASIDE, y, width: inside - beside, height: line }, words, kind));
                y += line;
            }
        }
        let picture = note.picture.clone().map(|picture| {
            y = y.max(top + PICTURE);
            (Area { x: WIDTH - ASIDE - PICTURE, y: top, width: PICTURE, height: PICTURE }, picture)
        });

        let (mut x, mut buttons) = (ASIDE, Vec::new());
        for choice in &note.choices {
            let widest = inside - 2 * IN_BUTTON;
            let words = super::wrap::cut(&choice.text, widest, |words| text.width(words, Kind::Button));
            let width = text.width(&words, Kind::Button) + 2 * IN_BUTTON;
            // What doesn't fit in one row isn't there.
            if x + width > WIDTH - ASIDE {
                break;
            }
            let area = Area { x, y: y + GAP + 2, width, height: BUTTON };
            buttons.push((area, Choice { text: words, ..choice.clone() }));
            x += width + GAP;
        }
        if !buttons.is_empty() {
            y += GAP + 2 + BUTTON;
        }
        // The line has its own room, or it sticks to the text.
        let time = if matches!(note.lifetime, Lifetime::Time(_)) { TIME + UNDER_TIME } else { 0 };
        Self { height: y + ABOVE + time, made_for: Some((style, age.to_owned())), from, texts, picture, buttons }
    }

    /// Itself, the button that closes it, and its own buttons. `lit` says how much a button lights up, by what it does.
    pub fn view(
        &self,
        which: WhichNote,
        note: &Note,
        theme: &Theme,
        radius: i32,
        now: Moment,
        lit: impl Fn(Action) -> f32,
    ) -> Vec<Part> {
        let whole = Area { x: 0, y: now.y, width: WIDTH, height: self.height };
        let seen = Area { height: now.height, ..whole };
        let down = |area: Area| Area { y: area.y + now.y, ..area };
        let does = |action| (!now.is_going).then_some(action);

        let around = if note.is_urgent { danger().faded(0.6) } else { thin_line(theme) };
        // Windows are behind it, so nothing shines through.
        let color = drawn(theme.surface);
        let mut shows =
            vec![(whole, Shape::Box { radius, color: color.faded(now.solid), line: around.faded(now.solid) })];
        let row = Area { x: ASIDE, y: ABOVE, width: WIDTH - 2 * ASIDE, height: TOP_ROW };
        let mut x = row.x;
        if let Some(sign) = &note.icon {
            let area = Area { y: row.y + (row.height - SIGN) / 2, width: SIGN, height: SIGN, ..row };
            shows.push((
                down(area),
                match sign {
                    Sign::Ours(icon) => Shape::Icon(*icon, drawn(theme.accent).faded(now.solid)),
                    Sign::Theirs(image) => Shape::Image(image.clone(), now.solid),
                },
            ));
            x += SIGN + 8;
        }
        let from = Area { x, width: row.width - (x - row.x), ..row };
        shows.push((down(from), Shape::Text(self.from.clone(), Kind::Tiny, drawn(theme.text_dim).faded(now.solid))));
        shows.extend(self.texts.iter().map(|(area, words, kind)| {
            let color = if *kind == Kind::Strong { drawn(theme.text) } else { drawn(theme.text).faded(0.85) };
            (down(*area), Shape::Text(words.clone(), *kind, color.faded(now.solid)))
        }));
        shows.extend(self.picture.iter().flat_map(|(area, image)| {
            // You see this where the picture is see-through.
            let color = card(theme, 0.0).faded(now.solid);
            let behind = Shape::Box { radius: PICTURE_RADIUS, color, line: color.faded(0.0) };
            [(down(*area), behind), (down(*area), Shape::Image(image.clone(), now.solid))]
        }));
        shows.extend(
            now.time
                .iter()
                .flat_map(|part| time_left(*part, radius, theme, now.solid))
                .map(|(area, shape)| (Area { y: whole.y + self.height - UNDER_TIME - TIME, ..area }, shape)),
        );
        let opens = note.opens.is_some().then_some(Action::OpenNote(which)).and_then(does);
        let mut parts = vec![Part { area: seen, shows, does: opens, menu: None }];

        let close =
            down(Area { x: WIDTH - ASIDE - CLOSE, y: ABOVE + (TOP_ROW - CLOSE) / 2, width: CLOSE, height: CLOSE });
        let closes = Action::CloseNote(which);
        let behind = hover(theme, lit(closes)).faded(now.solid);
        parts.push(Part {
            area: close.and(seen),
            shows: vec![
                (close, Shape::Box { radius: CLOSE / 2, color: behind, line: behind.faded(0.0) }),
                (close, Shape::Icon(Icon::CLOSE, drawn(theme.text).faded(now.solid))),
            ],
            does: does(closes),
            menu: None,
        });

        parts.extend(self.buttons.iter().enumerate().map(|(index, (area, choice))| {
            let area = down(*area);
            let chooses = Action::ChooseOnNote(which, index);
            let color = card(theme, lit(chooses)).faded(now.solid);
            let words = Area { x: area.x + IN_BUTTON, width: area.width - 2 * IN_BUTTON, ..area };
            Part {
                area: area.and(seen),
                shows: vec![
                    (area, Shape::Box { radius: BUTTON / 2, color, line: thin_line(theme).faded(now.solid) }),
                    (words, Shape::Text(choice.text.clone(), Kind::Button, drawn(theme.text).faded(now.solid))),
                ],
                does: does(chooses),
                menu: None,
            }
        }));
        parts
    }
}

/// How long the line with the time is, between the round corners of the card.
pub fn time_length(radius: i32) -> i32 {
    WIDTH - radius.max(2 * TIME)
}

/// It gets shorter to the left.
fn time_left(part: f32, radius: i32, theme: &Theme, solid: f32) -> [(Area, Shape); 2] {
    let all = time_length(radius);
    let shape = |color| Shape::Box { radius: TIME, color, line: drawn(theme.accent).faded(0.0) };
    let area = |width| Area { x: (WIDTH - all) / 2, y: 0, width, height: TIME };
    let left = (all as f32 * part.clamp(0.0, 1.0)).ceil() as i32;
    [(area(all), shape(thin_line(theme).faded(solid))), (area(left), shape(drawn(theme.accent).faded(solid)))]
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::theme::text_style;

    /// It has to look like it always did in Oblio, and these are the numbers of that. Only the line has more room now.
    #[test]
    fn everything_has_its_own_place_and_size() {
        let mut text = Text::new(text_style(&Theme::default()));
        let choice = Choice { name: "a".into(), text: "Not now".into() };
        let note = Note {
            app: "Mail".into(),
            icon: None,
            title: "One line".into(),
            body: "one\ntwo\nthree".into(),
            most_lines: 5,
            picture: None,
            lifetime: Lifetime::Stays,
            is_urgent: false,
            opens: None,
            choices: vec![choice],
        };
        let mut card = Card::default();
        card.fit(&note, "now", &mut text);
        let lines: Vec<(i32, i32)> = card.texts.iter().map(|(area, ..)| (area.y, area.height)).collect();
        // The title is 16 high and a line of the text 15, with 3 between them.
        assert_eq!(lines, [(36, 16), (55, 15), (70, 15), (85, 15)]);
        // The button is 32 wider than its words, 8 under the text, and 12 from the edge of the card.
        let button = card.buttons[0].0;
        assert_eq!((button.x, button.y, button.height, card.height), (14, 108, 30, 150));
        assert!((79..=81).contains(&button.width), "{button:?}");

        let quiet = Note { choices: Vec::new(), ..note };
        let mut card = Card::default();
        card.fit(&quiet, "now", &mut text);
        assert_eq!(card.height, 112);
        // The text ends at 100, and there's as much room between it and the line as there is above the first row.
        let quiet = Note { lifetime: Lifetime::Time(Duration::from_secs(7)), ..quiet };
        let mut card = Card::default();
        card.fit(&quiet, "now", &mut text);
        let moment = Moment { y: 0, height: card.height, solid: 1.0, time: Some(1.0), is_going: false };
        let parts = card.view(WhichNote::App(1), &quiet, &Theme::default(), 22, moment, |_| 0.0);
        let time = parts[0].shows.last().unwrap().0;
        assert_eq!((card.height, time), (120, Area { x: 11, y: 112, width: 350, height: 3 }));
        assert_eq!(parts[1].area, Area { x: 336, y: 10, width: 22, height: 22 });
    }
}
