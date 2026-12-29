// Notifications: what the shell itself has to say, what apps want, and what's around the cards.

use std::time::{Duration, Instant};

use oblio_settings::Edge;

use super::app::App;
use crate::{
    action::WhichNote,
    icon::Icon,
    motion::Animations,
    notifications::{Around, End, Heard, Lifetime, Note, Sign, Tell},
    surface::Screen,
    thing::Thing,
    world::World,
};

/// Your settings file can have a lot of mistakes, and each can take two lines.
const MOST_LINES: usize = 12;

/// How long you see which mode a desktop has now. It's only about what you just did.
const MODE_TIME: Duration = Duration::from_secs(3);

impl<S: Screen> App<S> {
    /// The compositor said how it is now.
    pub fn the_world_is(&mut self, now: World) {
        self.time();
        let before = std::mem::replace(&mut self.world, now);
        if self.world.has_another_mode_than(&before) {
            self.notifications.show(WhichNote::Mode, mode(&self.world), self.now);
        }
        self.round();
    }

    /// An app wants something with one of its own.
    pub fn hear_app(&mut self, heard: Heard) {
        let now = self.time();
        match heard {
            Heard::Show(number, note) => self.notifications.show(WhichNote::App(number), *note, now),
            Heard::Close(number) => self.notifications.close(WhichNote::App(number), End::ByApp, now),
        }
    }

    /// What apps have to hear.
    pub fn tells(&mut self) -> Vec<Tell> {
        self.notifications.tells()
    }

    /// When something looks different by itself.
    pub fn next(&self) -> Option<Instant> {
        self.notifications.next(self.now).into_iter().chain(self.glow.next(self.now)).min()
    }

    pub(super) fn settle_notifications(&mut self) {
        self.notifications.keep(WhichNote::Settings, mistakes(&self.world.mistakes), self.now);
        let around = Around {
            now: self.now,
            mouse: self.hand.at(Thing::Notifications),
            room: self.room(),
            at_bottom: self.notes_at_bottom(),
            radius: self.settings.menu.corner_radius,
            animations: Animations(self.settings.general.animations),
        };
        self.notifications.settle(&around, &mut self.text);
    }

    /// They're on the side of the bar.
    pub(super) fn notes_at_bottom(&self) -> bool {
        self.settings.bar.show && self.settings.bar.edge == Edge::Bottom
    }

    /// From the top of the screen to the bottom, without the bar and the dock.
    fn room(&self) -> i32 {
        let screen = self.screen.view(Thing::Background).map_or(0, |view| view.size.1);
        let panels = [&self.settings.bar, &self.settings.dock].into_iter();
        let taken = panels.filter(|panel| panel.show && !panel.edge.is_on_a_side()).map(|panel| panel.size);
        screen - taken.sum::<i32>()
    }
}

/// How new windows arrive on this desktop from now on.
fn mode(world: &World) -> Note {
    let (icon, title, does) = if world.tiles_new_windows {
        (Icon::TILED, "Tiled windows", "share the screen side by side")
    } else {
        (Icon::FLOATING, "Floating windows", "move freely")
    };
    Note {
        app: "Windows".into(),
        icon: Some(Sign::Ours(icon)),
        title: title.into(),
        body: format!("Desktop {}: new windows {does}", world.on_screen),
        most_lines: 2,
        picture: None,
        lifetime: Lifetime::Time(MODE_TIME),
        is_urgent: false,
        opens: None,
        choices: Vec::new(),
    }
}

/// What's wrong in the settings file. It stays until that's right, so it has no time.
fn mistakes(mistakes: &str) -> Option<Note> {
    (!mistakes.is_empty()).then(|| Note {
        app: "Settings".into(),
        icon: Some(Sign::Ours(Icon::WARNING)),
        title: "Your desktop settings need a look".into(),
        body: mistakes.to_owned(),
        most_lines: MOST_LINES,
        picture: None,
        lifetime: Lifetime::Stays,
        is_urgent: false,
        opens: None,
        choices: Vec::new(),
    })
}
