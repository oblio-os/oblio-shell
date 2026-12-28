use std::error::Error;

use super::{Place, View};
use crate::{text::Text, thing::Thing};

/// Where things are shown. The real one is `Surfaces`, and the tests have one of their own.
pub trait Screen {
    /// It should be there, and here. Returns how big it is, once the compositor has said so.
    fn open(&mut self, thing: Thing, place: Place) -> Result<Option<(i32, i32)>, Box<dyn Error>>;

    /// It should be gone.
    fn close(&mut self, thing: Thing);

    /// It should look like this. Returns whether that's something new.
    fn draw(&mut self, thing: Thing, view: View, text: &mut Text) -> Result<bool, Box<dyn Error>>;

    /// How it looks now. That's what you click on, and not what it's going to be.
    fn view(&self, thing: Thing) -> Option<&View>;
}
