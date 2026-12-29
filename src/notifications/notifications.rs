use std::time::{Duration, Instant};

use oblio_settings::Theme;

use super::{
    bus::{End, Tell},
    card::{Card, Moment, WIDTH, time_length},
    clock::Clock,
    note::{Lifetime, Note},
};
use crate::{
    action::{Action, WhichNote},
    motion::{self, Animations, Motion},
    picture::Color,
    surface::{Place, Shape, View},
    text::Text,
};

/// Between two cards, and from the edges of the screen.
const GAP: i32 = 8;
/// An app that goes wild can't fill the memory. The oldest ones make way.
const MOST: usize = 50;

/// The cards that are there, the newest one first.
#[derive(Default)]
pub struct Notifications {
    all: Vec<Shown>,
    /// What the shell itself says and you closed. It's still true, so it could come back every moment.
    closed: Vec<(WhichNote, Note)>,
    /// What apps have to hear about theirs.
    tells: Vec<Tell>,
    /// How tall it is with all of them. It gets smaller only when nothing moves any more: making a place on the screen smaller for every
    /// step looks jerky.
    height: i32,
    radius: i32,
    animations: Animations,
}

struct Shown {
    which: WhichNote,
    note: Note,
    card: Card,
    since: Instant,
    comes: Motion,
    /// Only if it goes by itself.
    clock: Option<Clock>,
    /// It's on its way out, and why.
    goes: Option<(Motion, End)>,
    /// There's no room for all of them. One that you can't see waits, and its time too.
    has_room: bool,
}

/// What everything around the cards is now.
pub struct Around {
    pub now: Instant,
    /// Where the mouse is on them.
    pub mouse: Option<(f64, f64)>,
    /// How tall all of them can be together.
    pub room: i32,
    /// They're at the bottom of the screen.
    pub at_bottom: bool,
    pub radius: i32,
    pub animations: Animations,
}

// What can happen.
impl Notifications {
    /// A new one, or one that says something else now. Its time starts again.
    pub fn show(&mut self, which: WhichNote, note: Note, now: Instant) {
        let clock = match note.lifetime {
            Lifetime::Time(total) => Some(Clock::new(total, now)),
            Lifetime::Stays => None,
        };
        let (card, goes) = (Card::default(), None);
        match self.all.iter_mut().find(|shown| shown.which == which) {
            // Its place stays the same, also when it was on its way out.
            Some(shown) => *shown = Shown { which, note, card, since: now, clock, goes, ..*shown },
            None => {
                let comes = Motion::new(now, motion::COMES, self.animations);
                self.all.insert(0, Shown { which, note, card, since: now, comes, clock, goes, has_room: true });
            }
        }
        while self.all.len() > MOST {
            self.all.pop().into_iter().for_each(|oldest| self.tell_end(oldest.which, End::Expired));
        }
    }

    /// Something that the shell itself sees. It's there for as long as it's true, and you can close it. Nothing when it isn't true.
    pub fn keep(&mut self, which: WhichNote, note: Option<Note>, now: Instant) {
        self.closed.retain(|(other, closed)| *other != which || Some(closed) == note.as_ref());
        let shown = self.all.iter().find(|shown| shown.which == which && shown.goes.is_none());
        match note {
            None => self.close(which, End::Expired, now),
            Some(note)
                if self.closed.iter().any(|(other, _)| *other == which)
                    || shown.is_some_and(|shown| shown.note == note) => {}
            Some(note) => self.show(which, note, now),
        }
    }

    pub fn close(&mut self, which: WhichNote, end: End, now: Instant) {
        let Some(shown) = self.all.iter_mut().find(|shown| shown.which == which && shown.goes.is_none()) else {
            return;
        };
        shown.goes = Some((Motion::new(now, motion::GOES, self.animations), end));
        // One that goes by itself says what happened, and that can happen again.
        if end == End::ByYou && !matches!(which, WhichNote::App(_)) && shown.note.lifetime == Lifetime::Stays {
            self.closed.push((which, shown.note.clone()));
        }
    }

    /// You clicked the card itself.
    pub fn open(&mut self, which: WhichNote, now: Instant) {
        let name = self.find(which).and_then(|shown| shown.note.opens.clone());
        self.choose_named(which, name, now);
    }

    /// You clicked this button on it.
    pub fn choose(&mut self, which: WhichNote, button: usize, now: Instant) {
        let name = self.find(which).and_then(|shown| Some(shown.note.choices.get(button)?.name.clone()));
        self.choose_named(which, name, now);
    }

    fn choose_named(&mut self, which: WhichNote, name: Option<String>, now: Instant) {
        if let (WhichNote::App(number), Some(name)) = (which, name) {
            self.tells.push(Tell::Chosen(number, name));
            self.close(which, End::ByYou, now);
        }
    }

    fn find(&self, which: WhichNote) -> Option<&Shown> {
        self.all.iter().find(|shown| shown.which == which && shown.goes.is_none())
    }

    fn tell_end(&mut self, which: WhichNote, end: End) {
        if let WhichNote::App(number) = which {
            self.tells.push(Tell::Ended(number, end));
        }
    }

    pub fn tells(&mut self) -> Vec<Tell> {
        std::mem::take(&mut self.tells)
    }
}

// The rules, after everything that happens.
impl Notifications {
    pub fn settle(&mut self, around: &Around, text: &mut Text) {
        let now = around.now;
        (self.radius, self.animations) = (around.radius, around.animations);
        for shown in &mut self.all {
            if shown.clock.is_some_and(|clock| clock.left(now).is_zero()) && shown.goes.is_none() {
                shown.goes = Some((Motion::new(now, motion::GOES, self.animations), End::Expired));
            }
        }
        // Only when it's gone its app hears so: until then it can still change it.
        let gone = |shown: &mut Shown| shown.goes.is_some_and(|(goes, _)| goes.is_there(now));
        for shown in self.all.extract_if(.., gone).collect::<Vec<_>>() {
            shown.goes.into_iter().for_each(|(_, end)| self.tell_end(shown.which, end));
        }

        let mut room = around.room;
        for (index, shown) in self.all.iter_mut().enumerate() {
            shown.card.fit(&shown.note, &age(now.saturating_duration_since(shown.since)), text);
            room -= shown.height(now) + shown.gap(now);
            // The newest one is always there.
            shown.has_room = index == 0 || room + GAP >= 0;
            if !shown.has_room {
                room = i32::MIN / 2;
            }
        }
        let needed = self.visible().map(|shown| shown.height(now) + shown.gap(now)).sum::<i32>() - GAP;
        self.height = if self.is_moving(now) { self.height.max(needed) } else { needed };

        // The one under the mouse stands still, so you can read it.
        let start = self.start(around.at_bottom, now);
        let under = around.mouse.and_then(|(_, y)| {
            let mut places = self.places(start, now);
            places.find(|(shown, top)| (f64::from(*top)..f64::from(top + shown.height(now))).contains(&y))
        });
        let under = under.map(|(shown, _)| shown.which);
        for shown in &mut self.all {
            let runs = shown.has_room && shown.goes.is_none() && Some(shown.which) != under;
            shown.clock.iter_mut().for_each(|clock| clock.runs(runs, now));
        }
    }

    /// When something looks different by itself. Nothing when everything rests.
    pub fn next(&self, now: Instant) -> Option<Instant> {
        let steps = time_length(self.radius) as u32;
        let next = |shown: &Shown| {
            let moves = shown.comes.next(now).or(shown.goes.and_then(|(goes, _)| goes.next(now)));
            // Its age changes every minute.
            let minutes = now.saturating_duration_since(shown.since).as_secs() / 60 + 1;
            let older = shown.since + Duration::from_secs(60 * minutes);
            [moves, shown.clock.and_then(|clock| clock.next(now, steps, self.animations)), Some(older)]
                .into_iter()
                .flatten()
                .min()
        };
        self.visible().filter_map(next).min()
    }

    fn is_moving(&self, now: Instant) -> bool {
        self.all.iter().any(|shown| shown.goes.is_some() || !shown.comes.is_there(now))
    }

    fn visible(&self) -> impl Iterator<Item = &Shown> {
        self.all.iter().filter(|shown| shown.has_room)
    }
}

// How it looks.
impl Notifications {
    pub fn place(&self, at_bottom: bool) -> Option<Place> {
        let size = (WIDTH, self.height);
        (!self.all.is_empty() && self.height > 0).then_some(Place::Corner { size, margin: GAP, at_bottom })
    }

    pub fn view(
        &self,
        theme: &Theme,
        now: Instant,
        lit: impl Fn(Action) -> f32,
        at_bottom: bool,
        size: (i32, i32),
    ) -> View {
        let mut parts = Vec::new();
        for (shown, y) in self.places(self.start(at_bottom, now), now) {
            let moment = Moment {
                y,
                height: shown.height(now),
                solid: shown.comes.part(now) * (1.0 - shown.going(now)),
                time: shown.clock.map(|clock| clock.part(now, self.animations)),
                is_going: shown.goes.is_some(),
            };
            parts.extend(shown.card.view(shown.which, &shown.note, theme, self.radius, moment, &lit));
        }
        View { size, back: Shape::Fill(Color(0)), parts }
    }

    /// Where the first card starts. At the bottom of the screen, it's the last one that stays where it is.
    fn start(&self, at_bottom: bool, now: Instant) -> i32 {
        let needed = self.visible().map(|shown| shown.height(now) + shown.gap(now)).sum::<i32>() - GAP;
        if at_bottom { self.height - needed } else { 0 }
    }

    /// Each card that you see, and where it starts.
    fn places(&self, start: i32, now: Instant) -> impl Iterator<Item = (&Shown, i32)> {
        self.visible().scan(start, move |y, shown| {
            let place = (shown, *y);
            *y += shown.height(now) + shown.gap(now);
            Some(place)
        })
    }
}

impl Shown {
    /// How far gone it is, from 0 to 1.
    fn going(&self, now: Instant) -> f32 {
        self.goes.map_or(0.0, |(goes, _)| goes.part(now))
    }

    /// It folds away, and the ones after it move up.
    fn height(&self, now: Instant) -> i32 {
        (self.card.height as f32 * (1.0 - self.going(now))).round() as i32
    }

    fn gap(&self, now: Instant) -> i32 {
        (GAP as f32 * (1.0 - self.going(now))).round() as i32
    }
}

/// How long ago that is.
fn age(of: Duration) -> String {
    let minutes = of.as_secs() / 60;
    match (minutes / 60 / 24, minutes / 60, minutes) {
        (0, 0, 0) => "now".into(),
        (0, 0, minutes) => format!("{minutes} min ago"),
        (0, hours, _) => format!("{hours} h ago"),
        (1, ..) => "1 day ago".into(),
        (days, ..) => format!("{days} days ago"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_remembers_what_you_closed_only_when_that_stays_true() {
        let (now, mut notifications) = (Instant::now(), Notifications::default());
        for (lifetime, remembers) in [(Lifetime::Time(Duration::from_secs(3)), 0), (Lifetime::Stays, 1)] {
            for title in ["one", "two"] {
                let note = Note {
                    app: String::new(),
                    icon: None,
                    title: title.into(),
                    body: String::new(),
                    most_lines: 1,
                    picture: None,
                    lifetime,
                    is_urgent: false,
                    opens: None,
                    choices: Vec::new(),
                };
                notifications.keep(WhichNote::Settings, Some(note), now);
                notifications.close(WhichNote::Settings, End::ByYou, now);
                assert_eq!(notifications.closed.len(), remembers, "{lifetime:?}");
            }
        }
    }

    #[test]
    fn it_says_how_long_ago_something_was() {
        let ages = [59, 60, 59 * 60, 60 * 60, 24 * 60 * 60 - 1, 24 * 60 * 60, 50 * 60 * 60];
        let says = ages.map(|seconds| age(Duration::from_secs(seconds)));
        assert_eq!(says, ["now", "1 min ago", "59 min ago", "1 h ago", "23 h ago", "1 day ago", "2 days ago"]);
    }
}
