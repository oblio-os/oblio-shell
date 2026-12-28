use super::app::App;
use crate::{
    background, bar, panel,
    surface::{Place, Screen, View},
    thing::Thing,
};

impl<S: Screen> App<S> {
    /// Where it goes. Nothing when it shouldn't be there.
    pub(super) fn place(&self, thing: Thing) -> Option<Place> {
        match thing {
            Thing::Background => Some(background::PLACE),
            Thing::Bar => panel::place(&self.settings.bar),
            Thing::Dock => panel::place(&self.settings.dock),
            Thing::Notifications => self.notifications.place(self.notes_at_bottom()),
            Thing::Menu => self.menu.place(),
        }
    }

    /// How it looks in this size.
    fn view(&self, thing: Thing, size: (i32, i32)) -> View {
        let theme = &self.settings.theme;
        match thing {
            Thing::Background => background::view(theme, size),
            Thing::Bar => bar::view(theme, &self.world, self.hand.on(thing), size),
            Thing::Dock => panel::view(theme, size),
            Thing::Notifications => {
                let lit = |action| self.glow.lit(action, self.now);
                self.notifications.view(theme, self.now, lit, self.notes_at_bottom(), size)
            }
            Thing::Menu => self.menu.view(theme, self.settings.menu.corner_radius, self.hand.on(thing), size),
        }
    }

    /// Make the screen look like it should. Returns whether something looks different.
    pub(super) fn show(&mut self) -> bool {
        // What's on something goes before it does.
        for thing in Thing::ALL.into_iter().rev().filter(|thing| self.place(*thing).is_none()).collect::<Vec<_>>() {
            self.screen.close(thing);
        }
        let mut new = false;
        for thing in Thing::ALL {
            let Some(place) = self.place(thing) else { continue };
            let shown = self.screen.open(thing, place).and_then(|size| match size {
                Some(size) => self.screen.draw(thing, self.view(thing, size), &mut self.text),
                None => Ok(false),
            });
            new |= self.trouble.hear(&format!("can't show the {}", thing.name()), shown).unwrap_or(false);
        }
        new
    }
}
