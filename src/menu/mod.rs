//! The one kind of menu there is. Every menu in the shell is a list of rows, and this makes them all look and work the same.

mod layout;
mod menu;

pub use layout::Row;
pub use menu::{Click, Menu};
