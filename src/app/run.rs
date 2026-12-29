use std::{error::Error, sync::mpsc::Sender, time::Instant};

use oblio_agreed::Line;
use oblio_say::say;
use oblio_settings::{Arrangement, News, SettingsFile};
use smithay_client_toolkit::reexports::{
    calloop::{
        EventLoop, Interest, LoopHandle, Mode, PostAction,
        channel::{Event, channel},
        generic::{Generic, NoIoDrop},
    },
    calloop_wayland_source::WaylandSource,
    client::{Connection, globals::registry_queue_init},
};

use super::wayland::Wayland;
use crate::{
    notifications::{self, Tell},
    surface::Screen,
    thing::Thing,
};

/// Start the shell, and run it until the compositor is gone.
pub fn run() -> Result<(), Box<dyn Error>> {
    let mut line = Line::take();
    line.waits();
    let connection = Connection::connect_to_env()?;
    let (offers, mut messages) = registry_queue_init(&connection)?;
    let mut shell = Wayland::new(&offers, &messages.handle())?;

    // First the mouse and the keyboard, then something to see. The compositor says only once that the mouse is on it, and whoever isn't
    // listening yet misses that.
    messages.roundtrip(&mut shell)?;
    let file = SettingsFile::yours();
    read_settings(&mut shell, &file);
    shell.app.round();

    // Sleep until the compositor says something, or until the settings change.
    let mut events: EventLoop<Wayland> = EventLoop::try_new()?;
    WaylandSource::new(connection, messages).insert(events.handle()).map_err(|failed| failed.error)?;
    if let Err(error) = watch_settings(&events.handle(), file) {
        say!("settings: changes only show after a restart: {error}");
    }
    let apps = listen_to_apps(&events.handle())?;
    while !shell.closed {
        // Sleep until something happens, or until something of ours looks different by itself.
        let wait = shell.app.next().map(|next| next.saturating_duration_since(Instant::now()));
        events.dispatch(wait, &mut shell)?;
        shell.app.round();
        shell.show_cursor();
        // When nobody listens any more, we said so.
        shell.app.tells().into_iter().for_each(|tell| _ = apps.send(tell));
        std::mem::take(&mut shell.app.asks).into_iter().for_each(|ask| shell.line.ask(ask));
        if shell.app.screen.view(Thing::Background).is_some() {
            line.works();
        }
    }
    // Then there's nothing left of us. As an error, or `oblio-session` thinks that we were done.
    Err("the compositor closed something of ours".into())
}

/// They can show notifications from now on. Returns where they hear what became of theirs.
fn listen_to_apps(on: &LoopHandle<'static, Wayland>) -> Result<Sender<Tell>, Box<dyn Error>> {
    let (sender, heard) = channel();
    on.insert_source(heard, |event, (), shell: &mut Wayland| {
        if let Event::Msg(heard) = event {
            shell.app.hear_app(heard);
        }
    })
    .map_err(|failed| failed.error.to_string())?;
    // It only fails when the shell ends.
    Ok(notifications::listen(move |heard| _ = sender.send(heard)))
}

/// The settings file is new or changed. The compositor reads it too, and tells us what's wrong in it. How windows are arranged is only for the
/// compositor.
fn read_settings(shell: &mut Wayland, file: &SettingsFile) {
    let (new, _) = file.read(&shell.app.settings, &Arrangement::default());
    if let Some((settings, _)) = new {
        shell.app.settings = settings;
    }
}

fn watch_settings(on: &LoopHandle<'static, Wayland>, file: SettingsFile) -> Result<(), Box<dyn Error>> {
    let news = file.watch()?;
    let read = move |_, news: &mut NoIoDrop<News>, shell: &mut Wayland| {
        if news.is_about_settings() {
            read_settings(shell, &file);
        }
        Ok(PostAction::Continue)
    };
    on.insert_source(Generic::new(news, Interest::READ, Mode::Level), read).map_err(|failed| failed.error)?;
    Ok(())
}
