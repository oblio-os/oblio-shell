use std::time::Instant;

use oblio_say::Trouble;
use oblio_settings::Settings;

use crate::{
    action::Action,
    hand::Hand,
    menu::Menu,
    motion::{Animations, Glow},
    notifications::Notifications,
    surface::Screen,
    text::Text,
    theme::text_style,
    thing::Thing,
    world::{Ask, World},
};

/// The whole shell, as separate pieces. It has no facts of its own, and it doesn't know what the screen is: in the tests it's another one.
pub struct App<S> {
    pub(super) settings: Settings,
    /// What the compositor said.
    pub(super) world: World,
    /// What we want from it. The loop passes it on, after everything that happens.
    pub(super) asks: Vec<Ask>,
    pub(super) menu: Menu,
    pub(super) notifications: Notifications,
    pub(super) hand: Hand,
    /// How much each button lights up.
    pub(super) glow: Glow<Action>,
    pub(super) text: Text,
    pub(super) screen: S,
    pub(super) trouble: Trouble,
    /// Says what time it is. In the tests it's another one.
    clock: Box<dyn Fn() -> Instant>,
    /// The time of this round: everything in it happens at once.
    pub(super) now: Instant,
}

/// Something new to see can put another part under the mouse, and that looks different again. It never takes more than this.
const MOST_ROUNDS: usize = 4;

impl<S: Screen> App<S> {
    pub fn new(screen: S, clock: Box<dyn Fn() -> Instant>) -> Self {
        let settings = Settings::default();
        Self {
            menu: Menu::default(),
            notifications: Notifications::default(),
            hand: Hand::default(),
            glow: Glow::default(),
            text: Text::new(text_style(&settings.theme)),
            settings,
            world: World::default(),
            asks: Vec::new(),
            screen,
            trouble: Trouble::default(),
            now: clock(),
            clock,
        }
    }

    /// What time it is, from now on.
    pub(super) fn time(&mut self) -> Instant {
        self.now = (self.clock)();
        self.now
    }

    /// Something happened. Make everything right again, and show it.
    pub fn round(&mut self) {
        self.time();
        for _ in 0..MOST_ROUNDS {
            self.settle();
            if !self.show() {
                return;
            }
        }
    }

    /// The rules. They hold after everything that happens, and nobody has to think of them.
    fn settle(&mut self) {
        self.text.choose(text_style(&self.settings.theme));
        self.settle_notifications();
        let there = Thing::ALL.map(|thing| self.place(thing).map(|_| thing));
        self.menu.stays_if(self.text.style(), |thing| there.contains(&Some(thing)));
        self.hand.look(|thing| self.screen.view(thing));
        self.glow.is_on(self.does(Thing::Notifications), self.now, Animations(self.settings.general.animations));
    }

    /// The mouse is on something that you can click.
    pub fn is_on_something(&self) -> bool {
        Thing::ALL.into_iter().any(|thing| self.hand.at(thing).is_some() && self.does(thing).is_some())
    }

    /// What a click would do now, on this thing.
    pub(super) fn does(&self, thing: Thing) -> Option<Action> {
        self.screen.view(thing)?.parts.get(self.hand.on(thing)?)?.does
    }
}
