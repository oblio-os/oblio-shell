use std::error::Error;

use smithay_client_toolkit::{
    compositor::CompositorState,
    reexports::client::{QueueHandle, protocol::wl_surface::WlSurface},
    shell::{
        WaylandSurface,
        wlr_layer::{Anchor, Layer, LayerShell, LayerSurface},
    },
    shm::Shm,
};

use crate::{
    picture::{Color, Picture},
    shell::Shell,
};

/// One colour behind everything, over the whole screen.
pub struct Background {
    pub layer: LayerSurface,
    /// How big the compositor says it is.
    size: (i32, i32),
    /// The size and the colour of what's drawn now.
    drawn: Option<((i32, i32), Color)>,
}

impl Background {
    pub fn new(surfaces: &CompositorState, layers: &LayerShell, queue: &QueueHandle<Shell>) -> Self {
        let surface = surfaces.create_surface(queue);
        let layer = layers.create_layer_surface(queue, surface, Layer::Background, Some("background"), None);
        layer.set_anchor(Anchor::all());
        // Under the bars too, not only in the room they leave.
        layer.set_exclusive_zone(-1);
        Self { layer, size: (0, 0), drawn: None }
    }

    /// Ask the compositor how big it may be. It's drawn when the answer comes.
    pub fn show(&self) {
        self.layer.commit();
    }

    pub fn surface(&self) -> &WlSurface {
        self.layer.wl_surface()
    }

    pub fn resize(&mut self, (width, height): (u32, u32)) {
        self.size = (width.try_into().unwrap_or(0), height.try_into().unwrap_or(0));
    }

    /// Draw it, unless it looks like this already.
    pub fn draw(&mut self, color: Color, shm: &Shm) -> Result<(), Box<dyn Error>> {
        if self.drawn == Some((self.size, color)) || self.size.0 == 0 || self.size.1 == 0 {
            return Ok(());
        }
        Picture::show(self.size, self.surface(), shm, |picture| picture.fill(picture.area(), color))?;
        self.drawn = Some((self.size, color));
        Ok(())
    }
}
