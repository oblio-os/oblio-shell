use super::app::App;
use crate::{action::Action, hand::Button, notifications::End, surface::Screen, thing::Thing};

/// What the compositor says that you did.
#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// The mouse is here on this thing.
    Moves(Thing, (f64, f64)),
    /// It's on nothing of ours.
    Leaves,
    Press {
        button: Button,
        /// The compositor's number for it. A menu can only open with one.
        number: u32,
    },
    LetGo(Button),
    Key(Key),
    /// You clicked somewhere else, so the compositor closed the menu.
    MenuGone,
}

#[derive(Clone, Copy, Debug)]
pub enum Key {
    Escape,
    Enter,
    Up,
    Down,
}

impl<S: Screen> App<S> {
    /// The door for everything that you do.
    pub fn hear(&mut self, event: Event) {
        self.time();
        match event {
            Event::Moves(thing, at) => self.hand.moves(thing, at),
            Event::Leaves => self.hand.leaves(),
            Event::Press { button, number } => self.press(button, number),
            Event::LetGo(button) => {
                // In a menu any button chooses. Everywhere else, only the left one clicks.
                let is_click = |thing: &Thing| *thing == Thing::Menu || button == Button::Left;
                if let Some(thing) = self.hand.let_go(button).filter(is_click) {
                    self.act(Action::Choose(thing));
                }
            }
            Event::Key(key) => {
                // Only a menu has the keyboard. Without one, none of these do anything.
                self.act(match key {
                    Key::Escape => Action::CloseMenu,
                    Key::Enter => Action::Choose(Thing::Menu),
                    Key::Up => Action::Next { on: Thing::Menu, down: false },
                    Key::Down => Action::Next { on: Thing::Menu, down: true },
                });
            }
            Event::MenuGone => self.act(Action::CloseMenu),
        }
        self.round();
    }

    fn press(&mut self, button: Button, number: u32) {
        let Some(press) = self.hand.press(button, number) else { return };
        // A click next to the menu closes it. The compositor does that too, but not when it's on something of ours.
        if press.thing != Thing::Menu {
            self.act(Action::CloseMenu);
        }
        let view = self.screen.view(press.thing).filter(|_| button == Button::Right);
        if let Some(menu) = view.and_then(|view| view.parts[view.part_at(press.at)?].menu) {
            self.act(Action::OpenMenu(menu));
        }
    }

    /// The door for everything that you ask for, however you did it.
    fn act(&mut self, action: Action) {
        match action {
            Action::OpenMenu(menu) => {
                if let Some(press) = self.hand.last_press() {
                    self.menu.open(menu, press, &mut self.text);
                }
            }
            Action::CloseMenu => self.menu.close(),
            Action::Next { on: thing, down } => {
                let next = self.screen.view(thing).and_then(|view| view.next(self.hand.on(thing), down));
                next.into_iter().for_each(|part| self.hand.go_to(thing, part));
            }
            Action::Choose(thing) => {
                if let Some(does) = self.does(thing) {
                    // First the menu closes, and then it happens.
                    self.act(Action::CloseMenu);
                    self.act(does);
                }
            }
            Action::CloseNote(which) => self.notifications.close(which, End::ByYou, self.now),
            Action::OpenNote(which) => self.notifications.open(which, self.now),
            Action::ChooseOnNote(which, button) => self.notifications.choose(which, button, self.now),
            Action::Ask(ask) => self.asks.push(ask),
            Action::NotYet(what) => crate::say::say!("{what}: this doesn't do anything yet"),
        }
    }
}
