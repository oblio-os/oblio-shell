//! The block that everything in the shell is made of: something on the screen, with parts that you can click.
//!
//! You say where it goes (`Place`) and how it looks (`View`), as often as you want. This finds out what's different, and does only that. It
//! doesn't know what the things are, only which one is which.

mod place;
mod screen;
mod sheet;
mod stretch;
mod surfaces;
mod view;

pub use place::Place;
pub use screen::Screen;
pub use stretch::Stretches;
pub use surfaces::Surfaces;
pub use view::{Part, Shape, View};
