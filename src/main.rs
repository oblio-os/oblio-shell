//! What you see on the desktop besides windows. For now that's the background and its menu, a bar with your desktops, an empty dock, and
//! notifications.
//! It's a normal program: it draws its own pictures, and the compositor puts them on the screen.
//!
//! Which part knows which:
//!
//! - `picture`, `icon`, `text` and `theme` draw. They don't know what for.
//! - `motion` is how something comes and goes, and lights up under the mouse.
//! - `surface` is the block that everything is made of: something on the screen, with parts that you can click. It draws only what's
//!   different.
//! - `world` is what there is on the desktop. The compositor says so, and `line` is how: our line to it.
//! - `folders` is where yours are, like Desktop.
//! - `background`, `bar`, `panel`, `menu` and `notifications` are the things themselves. Each says where it goes and how it looks, as plain values.
//! - `hand` is your mouse, and what you're on with it.
//! - `app` connects all of them. None of them can see it.
//! - `action` and `thing` are two lists that they share: what you can ask, and what there is.
//!
//! What we share with the compositor is in its repository, as crates: `oblio-settings` knows the settings file, `oblio-say` says what's wrong,
//! and `oblio-agreed` is how we tell `oblio-session` that we work.
//!
//! For something new on the screen, start with `thing.rs`.
//!
//! `boundaries.rs` checks this with the other tests.

mod action;
mod app;
mod background;
mod bar;
#[cfg(test)]
mod boundaries;
mod folders;
mod hand;
mod icon;
mod line;
mod menu;
mod motion;
mod notifications;
mod panel;
mod picture;
mod surface;
mod text;
mod theme;
mod thing;
mod world;

use std::process::ExitCode;

fn main() -> ExitCode {
    // The system names us after the file we came from, and an older one of us, that `oblio-session` went back to, has none.
    let _ = rustix::thread::set_name(c"oblio-shell");
    match app::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            oblio_say::say!("oblio-shell: {error}");
            ExitCode::FAILURE
        }
    }
}
