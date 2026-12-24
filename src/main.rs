//! What you see on the desktop besides windows. For now that's the background and its menu,
//! and an empty bar and dock.
//! It's a normal program: it draws its own pictures, and the compositor puts them on the screen.

mod background;
mod desktop_menu;
mod icon;
mod input;
mod menu;
mod panel;
mod picture;
mod settings;
mod shell;
mod text;
mod theme;
mod wayland;

use std::process::ExitCode;

fn main() -> ExitCode {
    // The system names us after the file we came from, and an older one of us, that `oblio-session` went back to, has none.
    let _ = rustix::thread::set_name(c"oblio-shell");
    match shell::Shell::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("oblio-shell: {error}");
            ExitCode::FAILURE
        }
    }
}
