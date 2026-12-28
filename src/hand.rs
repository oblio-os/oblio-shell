use crate::{surface::View, thing::Thing};

/// Your mouse, and which part you're on. It never needs to hear that something else is under it now: it looks again after everything
/// that happens.
#[derive(Default)]
pub struct Hand {
    /// What it's on, and where on it.
    mouse: Option<(Thing, (f64, f64))>,
    /// The part that it's on, the last time we looked.
    under: Option<(Thing, usize)>,
    /// The part that the arrow keys went to. The mouse can be on something else meanwhile. When it gets to another part of the same
    /// thing, you're on that one.
    keys: Option<(Thing, usize)>,
    /// What a button is down on, and which one.
    pressed: Option<(Thing, Button)>,
    last_press: Option<Press>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Button {
    Left,
    Right,
    /// The number is the one it has in Linux.
    Other(u32),
}

/// Where and when you pressed a button.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Press {
    pub thing: Thing,
    pub at: (f64, f64),
    /// The compositor's number for it.
    pub number: u32,
}

impl Hand {
    pub fn moves(&mut self, thing: Thing, at: (f64, f64)) {
        self.mouse = Some((thing, at));
    }

    /// Where the mouse is on this.
    pub fn at(&self, thing: Thing) -> Option<(f64, f64)> {
        self.mouse.filter(|(other, _)| *other == thing).map(|(_, at)| at)
    }

    /// It's on nothing of ours.
    pub fn leaves(&mut self) {
        self.mouse = None;
    }

    /// See what's under it, and whether the keys are still somewhere. `view` is how each thing looks now.
    pub fn look<'a>(&mut self, view: impl Fn(Thing) -> Option<&'a View>) {
        let under = self.mouse.and_then(|(thing, at)| Some((thing, view(thing)?.part_at(at)?)));
        let before = std::mem::replace(&mut self.under, under);
        self.keys.take_if(|(thing, part)| {
            let is_there = view(*thing).is_some_and(|view| view.parts.len() > *part);
            !is_there || on(before, *thing) != on(under, *thing)
        });
    }

    /// The part of this that you're on.
    pub fn on(&self, thing: Thing) -> Option<usize> {
        on(self.keys, thing).or(on(self.under, thing))
    }

    /// With the arrow keys.
    pub fn go_to(&mut self, thing: Thing, part: usize) {
        self.keys = Some((thing, part));
    }

    pub fn press(&mut self, button: Button, number: u32) -> Option<Press> {
        let press = self.mouse.map(|(thing, at)| Press { thing, at, number });
        self.pressed = press.map(|press| (press.thing, button));
        self.last_press = press;
        press
    }

    /// Returns what you chose a part of. When you slide off it first, you choose nothing.
    pub fn let_go(&mut self, button: Button) -> Option<Thing> {
        let (thing, _) = self.pressed.take_if(|(_, other)| *other == button)?;
        on(self.under, thing)?;
        // It's for what's under the mouse, wherever the keys went.
        self.keys.take_if(|(other, _)| *other == thing);
        Some(thing)
    }

    pub fn last_press(&self) -> Option<Press> {
        self.last_press
    }
}

fn on(place: Option<(Thing, usize)>, thing: Thing) -> Option<usize> {
    place.filter(|(other, _)| *other == thing).map(|(_, part)| part)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        action::Action,
        picture::{Area, Color},
        surface::{Part, Shape},
    };

    const LEFT: Button = Button::Left;

    /// Two rows above each other, 10 high.
    fn view() -> View {
        let part = |y| Part {
            area: Area { x: 0, y, width: 100, height: 10 },
            shows: Vec::new(),
            does: Some(Action::CloseMenu),
            menu: None,
        };
        View { size: (100, 20), back: Shape::Fill(Color(0)), parts: vec![part(0), part(10)] }
    }

    #[test]
    fn a_click_is_for_whats_under_the_mouse_and_not_where_the_keys_went() {
        let (mut hand, view) = (Hand::default(), view());
        hand.moves(Thing::Menu, (50.0, 5.0));
        hand.look(|_| Some(&view));
        hand.go_to(Thing::Menu, 1);
        hand.look(|_| Some(&view));
        assert_eq!(hand.on(Thing::Menu), Some(1));
        hand.press(LEFT, 1);
        assert_eq!((hand.let_go(LEFT), hand.on(Thing::Menu)), (Some(Thing::Menu), Some(0)));
    }

    #[test]
    fn youre_never_on_something_that_isnt_there() {
        let (mut hand, view) = (Hand::default(), view());
        hand.go_to(Thing::Menu, 1);
        hand.look(|_| Some(&view));
        assert_eq!(hand.on(Thing::Menu), Some(1));
        hand.look(|_| None);
        // Also not when there's a new one.
        hand.look(|_| Some(&view));
        assert_eq!(hand.on(Thing::Menu), None);
    }

    #[test]
    fn a_mouse_next_to_the_menu_leaves_the_keys_where_they_are() {
        let (mut hand, view) = (Hand::default(), view());
        hand.go_to(Thing::Menu, 1);
        for thing in [Thing::Background, Thing::Dock, Thing::Background] {
            hand.moves(thing, (50.0, 5.0));
            hand.look(|_| Some(&view));
            assert_eq!((hand.on(Thing::Menu), hand.on(thing)), (Some(1), Some(0)));
        }
        // A click there isn't for the menu either.
        hand.press(LEFT, 1);
        assert_eq!((hand.let_go(LEFT), hand.on(Thing::Menu)), (Some(Thing::Background), Some(1)));
        hand.leaves();
        hand.look(|_| Some(&view));
        assert_eq!(hand.on(Thing::Menu), Some(1));
        hand.moves(Thing::Menu, (50.0, 5.0));
        hand.look(|_| Some(&view));
        assert_eq!(hand.on(Thing::Menu), Some(0));
    }

    #[test]
    fn letting_go_of_another_button_changes_nothing() {
        let (mut hand, view) = (Hand::default(), view());
        hand.moves(Thing::Menu, (50.0, 5.0));
        hand.look(|_| Some(&view));
        hand.press(LEFT, 1);
        assert_eq!(hand.let_go(Button::Right), None);
        assert_eq!(hand.let_go(LEFT), Some(Thing::Menu));
        assert_eq!(hand.let_go(LEFT), None);
    }

    #[test]
    fn sliding_off_before_you_let_go_leaves_the_keys_where_they_are() {
        let (mut hand, view) = (Hand::default(), view());
        hand.moves(Thing::Menu, (50.0, 5.0));
        hand.look(|_| Some(&view));
        hand.press(LEFT, 1);
        hand.leaves();
        hand.look(|_| Some(&view));
        hand.go_to(Thing::Menu, 1);
        assert_eq!((hand.let_go(LEFT), hand.on(Thing::Menu)), (None, Some(1)));
    }
}
