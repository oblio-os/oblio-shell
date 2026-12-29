use crate::{
    action::{Action, WhichMenu},
    icon::Icon,
    picture::{Area, Color, Image, Picture},
    text::{Kind, Text},
};

/// How something looks and what you can click, as plain values. Two that are equal look the same, so nobody has to say that something
/// changed: we compare.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub size: (i32, i32),
    /// Behind all of it.
    pub back: Shape,
    /// From back to front.
    pub parts: Vec<Part>,
}

/// One part of it, like a row of a menu or an icon in the dock.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    /// Nothing of it goes past this.
    pub area: Area,
    pub shows: Vec<(Area, Shape)>,
    /// What a click does.
    pub does: Option<Action>,
    /// What a click with the right button opens.
    pub menu: Option<WhichMenu>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Fill(Color),
    /// With round corners, and a thin line just inside its edge.
    Box {
        radius: i32,
        color: Color,
        line: Color,
    },
    Icon(Icon, Color),
    /// This solid, from 0 to 1.
    Image(Image, f32),
    /// On one line, from the left, in the middle of the height.
    Text(String, Kind, Color),
}

impl View {
    /// The part here that you can click, if there is one.
    pub fn part_at(&self, (x, y): (f64, f64)) -> Option<usize> {
        self.parts.iter().rposition(|part| part.can_be_clicked() && part.area.contains(x, y))
    }

    /// The next part that you can choose, or the one before it. After the last one comes the first.
    pub fn next(&self, from: Option<usize>, down: bool) -> Option<usize> {
        let count = self.parts.len();
        let last = count.checked_sub(1)?;
        let (start, step) = if down { (from.unwrap_or(last), 1) } else { (from.unwrap_or(0), last) };
        (1..=count).map(|steps| (start + steps * step) % count).find(|index| self.parts[*index].does.is_some())
    }

    /// Make the pixels look like this. With `before`, they look like that one already, and only what's different is drawn again.
    pub fn paint(&self, before: Option<&Self>, text: &mut Text, pixels: &mut [[u8; 4]]) {
        let whole = self.whole();
        let mut on = Picture::new(self.size, pixels);
        for area in self.different(before) {
            on.only_in(area);
            on.clear();
            self.back.paint(whole, text, &mut on);
            for part in &self.parts {
                on.only_in(area.and(part.area));
                for (area, shape) in &part.shows {
                    if on.shows(shape.reach(*area)) {
                        shape.paint(*area, text, &mut on);
                    }
                }
            }
        }
    }

    /// Where this one looks different.
    pub fn different(&self, before: Option<&Self>) -> Vec<Area> {
        let is_alike = |before: &&Self| {
            self.size == before.size && self.back == before.back && self.parts.len() == before.parts.len()
        };
        let Some(before) = before.filter(is_alike) else { return vec![self.whole()] };
        let mut areas = Vec::new();
        for (now, before) in self.parts.iter().zip(&before.parts) {
            if now.area != before.area || now.shows.len() != before.shows.len() {
                areas.extend([now.area, before.area]);
                continue;
            }
            let shows = now.shows.iter().zip(&before.shows).filter(|(now, before)| now != before);
            areas.extend(shows.map(|((area, now), (old, before))| now.different(*area, before, *old)));
        }
        joined(areas)
    }

    /// There's nothing on it.
    pub fn is_one_color(&self) -> bool {
        matches!(self.back, Shape::Fill(_)) && self.parts.iter().all(|part| part.shows.is_empty())
    }

    /// The smallest one that has its colour.
    pub fn one_pixel(&self) -> Self {
        Self { size: (1, 1), back: self.back.clone(), parts: Vec::new() }
    }

    /// Nothing shines through it, so the compositor doesn't have to draw what's behind it.
    pub fn is_solid(&self) -> bool {
        matches!(self.back, Shape::Fill(Color(color)) if color >> 24 == 0xFF)
    }

    fn whole(&self) -> Area {
        Area { x: 0, y: 0, width: self.size.0, height: self.size.1 }
    }
}

/// Areas that overlap become one, or what's in both is drawn twice. Not when that one is bigger than the two together.
fn joined(areas: Vec<Area>) -> Vec<Area> {
    let pixels = |area: Area| i64::from(area.width) * i64::from(area.height);
    let mut joined: Vec<Area> = Vec::new();
    let better = |one: Area, other: Area| pixels(one.with(other)) < pixels(one) + pixels(other);
    for mut area in areas.into_iter().filter(|area| !area.is_empty()) {
        while let Some(other) = joined.iter().position(|other| better(area, *other)) {
            area = area.with(joined.swap_remove(other));
        }
        joined.push(area);
    }
    joined
}

impl Part {
    fn can_be_clicked(&self) -> bool {
        self.does.is_some() || self.menu.is_some()
    }
}

impl Shape {
    /// Everything that it can draw on. Letters can stick out a bit.
    fn reach(&self, area: Area) -> Area {
        let more = if matches!(self, Self::Text(..)) { 4 } else { 0 };
        Area { x: area.x - more, y: area.y - more, width: area.width + 2 * more, height: area.height + 2 * more }
    }

    /// Where this looks different from what was there `before`.
    fn different(&self, area: Area, before: &Self, old: Area) -> Area {
        let both = self.reach(area).with(before.reach(old));
        match self {
            // The same box, but longer or shorter: like a line that shows how much is left. Then only its end is different.
            Self::Box { radius, .. } if self == before && old == (Area { width: old.width, ..area }) => {
                // Its corners bend here, and at the edge it isn't solid.
                let end = radius + 2;
                let same = area.width.min(old.width) - end;
                if same > end { Area { x: both.x + same, width: both.width - same, ..both } } else { both }
            }
            _ => both,
        }
    }

    fn paint(&self, area: Area, text: &mut Text, on: &mut Picture) {
        match self {
            Self::Fill(color) => on.fill(area, *color),
            Self::Box { radius, color, line } => on.rounded_box(area, *radius, *color, *line),
            Self::Icon(icon, color) => icon.draw(area, *color, on),
            Self::Image(image, solid) => on.image(area, image, *solid),
            Self::Text(words, kind, color) => text.write(words, *kind, area, *color, on),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parts above each other, 10 high. The ones with a name do something.
    fn view(parts: &[Option<&'static str>]) -> View {
        let parts = parts.iter().zip(0..).map(|(name, index)| Part {
            area: Area { x: 5, y: index * 10, width: 90, height: 10 },
            shows: Vec::new(),
            does: name.map(Action::NotYet),
            menu: None,
        });
        View { size: (100, 100), back: Shape::Fill(Color(0)), parts: parts.collect() }
    }

    #[test]
    fn the_mouse_finds_what_you_can_click_and_the_front_one_first() {
        let mut view = view(&[Some("a"), None, Some("b")]);
        let found = [5.0, 15.0, 25.0, 35.0].map(|y| view.part_at((50.0, y)));
        assert_eq!((found, view.part_at((2.0, 5.0))), ([Some(0), None, Some(2), None], None));
        view.parts[2].area = view.parts[0].area;
        assert_eq!(view.part_at((50.0, 5.0)), Some(2));
        // One with only a menu counts too.
        view.parts[1].menu = Some(WhichMenu::Desktop);
        assert_eq!(view.part_at((50.0, 15.0)), Some(1));
    }

    #[test]
    fn the_arrow_keys_skip_what_does_nothing_and_go_around() {
        let rows = view(&[Some("a"), None, Some("b"), Some("c")]);
        assert_eq!((rows.next(None, true), rows.next(None, false)), (Some(0), Some(3)));
        assert_eq!((rows.next(Some(0), true), rows.next(Some(2), false)), (Some(2), Some(0)));
        assert_eq!((rows.next(Some(3), true), rows.next(Some(0), false)), (Some(0), Some(3)));
        assert_eq!((view(&[]).next(None, true), view(&[None]).next(None, false)), (None, None));
    }

    #[test]
    fn of_a_box_that_gets_longer_or_shorter_only_the_end_is_drawn_again() {
        let mut text = Text::new(crate::text::Style { font: "Inter".into(), size: 13 });
        for (radius, height) in [(0, 3), (3, 3), (6, 20), (10, 9)] {
            let with = |width| {
                let (color, line) = (Color(0xFF336699), Color(0x80FFFFFF));
                let shows = vec![(Area { x: 5, y: 4, width, height }, Shape::Box { radius, color, line })];
                let area = Area { x: 0, y: 0, width: 100, height: 30 };
                View {
                    size: (100, 30),
                    back: Shape::Fill(Color(0)),
                    parts: vec![Part { area, shows, does: None, menu: None }],
                }
            };
            let mut fresh = |view: &View, before: Option<&View>, mut pixels: Vec<[u8; 4]>| {
                view.paint(before, &mut text, &mut pixels);
                pixels
            };
            for (from, to) in (0..=90).flat_map(|from| [0, 1, 40, 90, from + 1].map(|to| (from, to))) {
                let (before, after) = (with(from), with(to));
                let pixels = fresh(&before, None, vec![[0; 4]; 3000]);
                let new = fresh(&after, None, vec![[0; 4]; 3000]);
                assert!(fresh(&after, Some(&before), pixels) == new, "radius {radius}, from {from} to {to}");
            }
            let end = with(80).different(Some(&with(79)));
            assert!(end[0].width <= radius + 3 && end[0].x + end[0].width == 85, "{end:?}");
        }
    }

    #[test]
    fn what_overlaps_is_drawn_once() {
        let area = |x, y, width, height| Area { x, y, width, height };
        // The third one brings the first two together.
        assert_eq!(joined(vec![area(0, 0, 10, 10), area(12, 0, 10, 10), area(5, 0, 12, 10)]), [area(0, 0, 22, 10)]);
        assert_eq!(joined(vec![area(0, 0, 10, 10), area(3, 3, 2, 2), area(0, 0, 10, 10)]), [area(0, 0, 10, 10)]);
        // One around both would be a lot more.
        let cross = vec![area(0, 45, 100, 10), area(45, 0, 10, 100)];
        assert_eq!(joined(cross.clone()), cross);
        assert_eq!(joined(vec![area(0, 0, 5, 0), area(1, 1, -3, 9)]), []);
    }

    #[test]
    fn only_something_with_nothing_on_it_is_one_colour() {
        let mut view = view(&[Some("a")]);
        assert!(view.is_one_color() && !view.is_solid());
        view.back = Shape::Fill(Color(0xFF123456));
        assert!(view.is_solid());
        let mut text = Text::new(crate::text::Style { font: "Inter".into(), size: 13 });
        let mut paint = |view: &View| {
            let mut pixels = vec![[0; 4]; (view.size.0 * view.size.1) as usize];
            view.paint(None, &mut text, &mut pixels);
            pixels
        };
        let (all, one) = (paint(&view), paint(&view.one_pixel()));
        assert!(one.len() == 1 && all.iter().all(|pixel| *pixel == one[0]));
        let area = view.parts[0].area;
        view.parts[0].shows.push((area, Shape::Fill(Color(0xFFFFFFFF))));
        assert!(!view.is_one_color());
    }
}
