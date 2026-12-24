use std::error::Error;

use smithay_client_toolkit::{
    compositor::CompositorState,
    output::OutputState,
    reexports::{
        calloop::{
            EventLoop, Interest, LoopHandle, Mode, PostAction,
            generic::{Generic, NoIoDrop},
        },
        calloop_wayland_source::WaylandSource,
        client::{
            Connection, QueueHandle,
            globals::registry_queue_init,
            protocol::{wl_keyboard::WlKeyboard, wl_pointer::WlPointer},
        },
    },
    registry::RegistryState,
    seat::SeatState,
    shell::{wlr_layer::LayerShell, xdg::XdgShell},
    shm::Shm,
};

use crate::{
    background::Background,
    menu::Menu,
    panel::Panel,
    settings::{self, News, Settings},
    text::Text,
};

pub struct Shell {
    pub background: Background,
    pub bar: Panel,
    pub dock: Panel,
    /// Only while it's open.
    pub menu: Option<Menu>,
    pub text: Text,
    pub settings: Settings,
    pub mouse: Option<WlPointer>,
    pub keyboard: Option<WlKeyboard>,
    pub closed: bool,

    // What the compositor offers, kept by the library.
    pub registry: RegistryState,
    pub screens: OutputState,
    pub seats: SeatState,
    pub surfaces: CompositorState,
    pub layers: LayerShell,
    pub popups: XdgShell,
    pub shm: Shm,
    queue: QueueHandle<Self>,
}

impl Shell {
    pub fn run() -> Result<(), Box<dyn Error>> {
        let connection = Connection::connect_to_env()?;
        let (offers, mut messages) = registry_queue_init(&connection)?;
        let queue = messages.handle();

        let surfaces = CompositorState::bind(&offers, &queue)?;
        let layers = LayerShell::bind(&offers, &queue)?;
        let settings = Settings::default();
        let mut shell = Self {
            background: Background::new(&surfaces, &layers, &queue),
            bar: Panel::new("bar", settings.bar),
            dock: Panel::new("dock", settings.dock),
            menu: None,
            text: Text::new(),
            settings,
            mouse: None,
            keyboard: None,
            closed: false,
            registry: RegistryState::new(&offers),
            screens: OutputState::new(&offers, &queue),
            seats: SeatState::new(&offers, &queue),
            surfaces,
            layers,
            popups: XdgShell::bind(&offers, &queue)?,
            shm: Shm::bind(&offers, &queue)?,
            queue,
        };

        // First the mouse and the keyboard, then something to see. The compositor says only once that the mouse is on it, and
        // whoever isn't listening yet misses that.
        messages.roundtrip(&mut shell)?;
        shell.background.show();
        shell.read_settings();
        shell.draw_panels();

        // Sleep until the compositor says something, or until the settings change.
        let mut events: EventLoop<Self> = EventLoop::try_new()?;
        WaylandSource::new(connection, messages).insert(events.handle()).map_err(|failed| failed.error)?;
        if let Err(error) = watch_settings(&events.handle()) {
            eprintln!("settings: changes only show after a restart: {error}");
        }
        while !shell.closed {
            events.dispatch(None, &mut shell)?;
        }
        Ok(())
    }

    /// The settings file is new or changed. With a mistake in it, everything stays as it was.
    fn read_settings(&mut self) {
        let new = match Settings::read(&self.settings) {
            Ok(new) if new == self.settings => return,
            Ok(new) => new,
            Err(error) => return eprintln!("settings: {error}"),
        };
        let (old, now) = (&self.settings.theme, &new.theme);
        if (&old.font, old.text_size) != (&now.font, now.text_size) {
            // An open menu was made to fit the old text.
            self.menu = None;
            self.text.choose(&now.font, now.text_size);
        }
        self.settings = new;
        self.draw_background();
        self.draw_panels();
        self.draw_menu();
    }

    pub fn draw_background(&mut self) {
        if let Err(error) = self.background.draw(self.settings.theme.background, &self.shm) {
            eprintln!("can't draw the background: {error}");
        }
    }

    /// Put the bar and the dock where the settings say, and draw them.
    pub fn draw_panels(&mut self) {
        let Settings { theme, bar, dock, .. } = &self.settings;
        for (panel, settings) in [(&mut self.bar, bar), (&mut self.dock, dock)] {
            panel.follow(*settings, &self.surfaces, &self.layers, &self.queue);
            if let Err(error) = panel.draw(theme.surface, &self.shm) {
                eprintln!("can't draw a panel: {error}");
            }
        }
    }
}

fn watch_settings(on: &LoopHandle<'static, Shell>) -> Result<(), Box<dyn Error>> {
    let read = |_, news: &mut NoIoDrop<News>, shell: &mut Shell| {
        if news.is_about_settings() {
            shell.read_settings();
        }
        Ok(PostAction::Continue)
    };
    on.insert_source(Generic::new(settings::watch()?, Interest::READ, Mode::Level), read)
        .map_err(|failed| failed.error)?;
    Ok(())
}
