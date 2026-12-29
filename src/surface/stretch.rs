use smithay_client_toolkit::{
    dispatch2::Dispatch2,
    reexports::{
        client::{Connection, Dispatch, Proxy, QueueHandle, globals::GlobalList, protocol::wl_surface::WlSurface},
        protocols::wp::viewporter::client::{wp_viewport::WpViewport, wp_viewporter::WpViewporter},
    },
};

/// The compositor can show a picture bigger than it is. For a single colour, one pixel is enough then, and not one for each on the screen.
pub struct Stretches(WpViewporter);

/// One that's shown in another size. When this is gone, it's in its own size again, from its next picture on.
pub struct Stretch(WpViewport);

/// It never says anything.
pub struct Silent;

impl Stretches {
    /// Not every compositor can do it.
    pub fn new<S>(offers: &GlobalList, queue: &QueueHandle<S>) -> Option<Self>
    where
        S: Dispatch<WpViewporter, Silent> + 'static,
    {
        offers.bind(queue, 1..=1, Silent).ok().map(Self)
    }

    pub fn on<S>(&self, surface: &WlSurface, queue: &QueueHandle<S>) -> Stretch
    where
        S: Dispatch<WpViewport, Silent> + 'static,
    {
        Stretch(self.0.get_viewport(surface, queue, Silent))
    }
}

impl Stretch {
    pub fn to(&self, (width, height): (i32, i32)) {
        self.0.set_destination(width, height);
    }
}

impl Drop for Stretch {
    fn drop(&mut self) {
        self.0.destroy();
    }
}

impl<S> Dispatch2<WpViewporter, S> for Silent {
    fn event(
        &self,
        _: &mut S,
        _: &WpViewporter,
        _: <WpViewporter as Proxy>::Event,
        _: &Connection,
        _: &QueueHandle<S>,
    ) {
    }
}

impl<S> Dispatch2<WpViewport, S> for Silent {
    fn event(&self, _: &mut S, _: &WpViewport, _: <WpViewport as Proxy>::Event, _: &Connection, _: &QueueHandle<S>) {}
}
