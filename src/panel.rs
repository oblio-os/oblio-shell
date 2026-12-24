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
    settings::{Edge, PanelSettings},
    shell::Shell,
};

/// A strip along a whole edge of the screen: the bar, or the dock. Empty for now. It asks the compositor to keep its room free,
/// and the compositor moves the windows.
pub struct Panel {
    name: &'static str,
    settings: PanelSettings,
    /// Nothing while it's switched off.
    layer: Option<LayerSurface>,
    /// Where it was, when it goes to another edge. This stays until the new one is drawn, so the windows move only once.
    old: Option<LayerSurface>,
    /// How long the compositor says it is. 0 until it has said so.
    length: i32,
    /// The size and the colour of what's drawn now.
    drawn: Option<((i32, i32), Color)>,
}

impl Panel {
    pub fn new(name: &'static str, settings: PanelSettings) -> Self {
        Self { name, settings, layer: None, old: None, length: 0, drawn: None }
    }

    /// Do what the settings say. A new size or colour shows with the next drawing.
    pub fn follow(
        &mut self,
        settings: PanelSettings,
        surfaces: &CompositorState,
        layers: &LayerShell,
        queue: &QueueHandle<Shell>,
    ) {
        let moves = settings.edge != self.settings.edge;
        self.settings = settings;
        if !settings.show {
            (self.layer, self.old) = (None, None);
        } else if self.layer.is_none() || moves {
            let layer =
                layers.create_layer_surface(queue, surfaces.create_surface(queue), Layer::Top, Some(self.name), None);
            self.ask_room(&layer);
            // Nothing drawn yet: this asks the compositor how long it may be.
            layer.commit();
            let before = self.layer.replace(layer);
            // One that never got drawn isn't worth keeping.
            if self.drawn.take().is_some() {
                self.old = before;
            }
            self.length = 0;
        }
    }

    /// The compositor says how big this surface is. That can be another one than ours.
    pub fn resize(&mut self, surface: &WlSurface, (width, height): (u32, u32)) {
        if self.layer.as_ref().is_some_and(|layer| layer.wl_surface() == surface) {
            let length = if self.settings.edge.is_on_a_side() { height } else { width };
            self.length = length.try_into().unwrap_or(0);
        }
    }

    /// Draw it, unless it looks like this already.
    pub fn draw(&mut self, color: Color, shm: &Shm) -> Result<(), Box<dyn Error>> {
        let PanelSettings { edge, size, .. } = self.settings;
        let size = if edge.is_on_a_side() { (size, self.length) } else { (self.length, size) };
        let Some(layer) = self.layer.as_ref().filter(|_| self.length > 0 && self.drawn != Some((size, color))) else {
            return Ok(());
        };
        // Together with the picture, so the panel and its room always change at the same time.
        self.ask_room(layer);
        Picture::show(size, layer.wl_surface(), shm, |picture| picture.fill(picture.area(), color))?;
        self.drawn = Some((size, color));
        self.old = None;
        Ok(())
    }

    /// Which edge it's on, how thick it is, and that windows stay out of it.
    fn ask_room(&self, layer: &LayerSurface) {
        let PanelSettings { edge, size, .. } = self.settings;
        layer.set_anchor(match edge {
            Edge::Top => Anchor::TOP | Anchor::LEFT | Anchor::RIGHT,
            Edge::Bottom => Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT,
            Edge::Left => Anchor::LEFT | Anchor::TOP | Anchor::BOTTOM,
            Edge::Right => Anchor::RIGHT | Anchor::TOP | Anchor::BOTTOM,
        });
        // 0 is as long as fits.
        let thickness = size.unsigned_abs();
        let (width, height) = if edge.is_on_a_side() { (thickness, 0) } else { (0, thickness) };
        layer.set_size(width, height);
        layer.set_exclusive_zone(size);
    }
}
