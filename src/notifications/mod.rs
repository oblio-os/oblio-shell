//! Notifications: cards in the corner of the screen, from the shell itself and from apps.
//!
//! - `note` is what someone wants to say, as plain values.
//! - `notifications` has the ones that are there, and the rules: how long they stay, and in which order.
//! - `clock` is the time that one has left. Not every one has a clock.
//! - `card` is how one looks. `wrap` breaks its text into lines.
//! - `bus` is how apps get here: the way every Linux desktop has for it, on D-Bus. `pictures` finds what they want to show with it.

mod bus;
mod card;
mod clock;
mod note;
mod notifications;
mod pictures;
mod wrap;

pub use bus::{End, Heard, Tell, listen};
#[cfg(test)]
pub use note::Choice;
pub use note::{Lifetime, Note, Sign};
pub use notifications::{Around, Notifications};
