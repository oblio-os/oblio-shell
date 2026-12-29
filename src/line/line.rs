use smithay_client_toolkit::{
    dispatch2::Dispatch2,
    reexports::client::{Connection, Dispatch, Proxy, QueueHandle, globals::GlobalList},
};

use super::protocol::oblio_shell_v1::{Event, Kind, OblioShellV1, REQ_OPEN_DEFAULT_SINCE};
use crate::{
    folders,
    world::{Ask, World},
};

/// Our line to the compositor: it says what there is, and we ask.
pub struct Line {
    /// Nothing with another compositor, or an older one of ours. Then we know nothing, and show nothing of it.
    compositor: Option<OblioShellV1>,
    /// What it said until now. It only counts when it says that this is all of it.
    coming: World,
}

/// Whoever has the line hears it when there's something new.
pub trait Hears {
    fn line(&mut self) -> &mut Line;
    fn the_world_is(&mut self, world: World);
}

impl Line {
    pub fn new<S: Dispatch<OblioShellV1, FromCompositor> + 'static>(
        offers: &GlobalList,
        queue: &QueueHandle<S>,
    ) -> Self {
        let compositor = offers.bind(queue, 1..=OblioShellV1::interface().version, FromCompositor);
        if let Err(error) = &compositor {
            oblio_say::say!("the compositor doesn't say which desktops there are: {error}");
        }
        Self { compositor: compositor.ok(), coming: World::default() }
    }

    pub fn ask(&self, ask: Ask) {
        let Some(compositor) = &self.compositor else { return };
        match ask {
            Ask::GoTo(desktop) => compositor.go_to(desktop),
            Ask::OpenTerminalOnDesktop if compositor.version() >= REQ_OPEN_DEFAULT_SINCE => {
                // A name that isn't text can't be sent. Then it opens in your home folder.
                let folder = folders::desktop().and_then(|folder| folder.into_os_string().into_string().ok());
                compositor.open_default(Kind::Terminal, folder.unwrap_or_default());
            }
            // To say a word that it doesn't know would be the end of us.
            Ask::OpenTerminalOnDesktop => oblio_say::say!("this compositor is too old to open apps for us"),
        }
    }

    /// Returns the world when all of it is there.
    fn hear(&mut self, event: Event) -> Option<World> {
        match event {
            Event::Desktops { count } => self.coming.desktops = count,
            Event::OnScreen { desktop } => self.coming.on_screen = desktop,
            Event::Mistakes { text } => self.coming.mistakes = text,
            Event::TilesNewWindows { yes } => self.coming.tiles_new_windows = yes == 1,
            Event::Done => return Some(self.coming.clone()),
        }
        None
    }
}

/// What comes in on this line.
pub struct FromCompositor;

impl<S: Hears> Dispatch2<OblioShellV1, S> for FromCompositor {
    fn event(&self, shell: &mut S, _: &OblioShellV1, event: Event, _: &Connection, _: &QueueHandle<S>) {
        if let Some(world) = shell.line().hear(event) {
            shell.the_world_is(world);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_counts_until_its_all_there() {
        let mut line = Line { compositor: None, coming: World::default() };
        assert_eq!(line.hear(Event::Desktops { count: 5 }), None);
        assert_eq!(line.hear(Event::OnScreen { desktop: 2 }), None);
        let mistakes = String::from("line 3: no");
        assert_eq!(line.hear(Event::Mistakes { text: mistakes.clone() }), None);
        assert_eq!(line.hear(Event::TilesNewWindows { yes: 1 }), None);
        let world = World { desktops: 5, on_screen: 2, tiles_new_windows: true, mistakes };
        assert_eq!(line.hear(Event::Done), Some(world.clone()));
        // Only what's different comes, and the rest stays.
        assert_eq!(line.hear(Event::OnScreen { desktop: 3 }), None);
        assert_eq!(line.hear(Event::Done), Some(World { on_screen: 3, ..world }));
    }
}
