//! Where it all comes together. Nothing else knows this folder.
//!
//! Everything that happens takes the same three steps: it changes something (`act.rs`), then the rules hold again (`settle`), and then
//! what looks different is drawn (`show.rs`). So whatever changes something never has to say that something needs drawing.

mod act;
mod app;
mod notes;
mod run;
mod show;
#[cfg(test)]
mod tests;
mod wayland;

pub use run::run;
