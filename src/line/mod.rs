//! The line to the compositor. What can be said on it is in `oblio-shell.xml`.
//!
//! For something new that the shell should know: first that file, then `world.rs`, and then `line.rs` says how it gets there.

mod line;
mod protocol;

pub use line::{Hears, Line};
