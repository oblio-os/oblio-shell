use std::{error::Error, rc::Rc};

use smithay_client_toolkit::{
    reexports::client::protocol::wl_shm::Format,
    shm::{
        Shm,
        slot::{Buffer, SlotPool},
    },
};

use super::View;
use crate::text::Text;

/// The compositor reads one while we draw on the other.
const MOST: usize = 2;

/// Memory with a picture in it, that the compositor can read too.
pub struct Sheet {
    memory: SlotPool,
    picture: Buffer,
    /// What's on it.
    shows: Option<Rc<View>>,
}

/// The ones that something on the screen uses in turn. New memory for every picture takes the system longer than drawing it.
#[derive(Default)]
pub struct Sheets(Vec<Sheet>);

impl Sheets {
    /// One that looks like this. It's drawn on the one that's free: only what's different from what's on that already.
    pub fn draw(&mut self, view: &Rc<View>, text: &mut Text, memory: &Shm) -> Result<&Buffer, Box<dyn Error>> {
        self.0.retain(|sheet| {
            sheet.shows.as_ref().is_some_and(|shows| (shows.size, shows.is_solid()) == (view.size, view.is_solid()))
        });
        let free = self.0.iter_mut().position(|sheet| sheet.picture.canvas(&mut sheet.memory).is_some());
        let mut sheet = match free {
            Some(free) => self.0.remove(free),
            None => Sheet::new(view, memory)?,
        };
        let pixels = sheet.picture.canvas(&mut sheet.memory).ok_or("the compositor still reads it")?;
        view.paint(sheet.shows.as_deref(), text, pixels.as_chunks_mut().0);
        sheet.shows = Some(view.clone());
        self.0.insert(0, sheet);
        // One that the compositor still reads is gone once it's done with it.
        self.0.truncate(MOST);
        Ok(&self.0[0].picture)
    }
}

impl Sheet {
    fn new(view: &View, memory: &Shm) -> Result<Self, Box<dyn Error>> {
        let (width, height) = view.size;
        let mut memory = SlotPool::new(usize::try_from(width)? * usize::try_from(height)? * 4, memory)?;
        // The one without transparency also tells the compositor that there is none.
        let kind = if view.is_solid() { Format::Xrgb8888 } else { Format::Argb8888 };
        let (picture, _) = memory.create_buffer(width, height, width * 4, kind)?;
        Ok(Self { memory, picture, shows: None })
    }
}
