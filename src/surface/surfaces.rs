// The only place that makes something on the real screen.

use std::{error::Error, rc::Rc};

use oblio_settings::Edge;
use smithay_client_toolkit::{
    compositor::{CompositorState, SurfaceData},
    reexports::{
        client::{
            Dispatch, QueueHandle,
            protocol::{wl_seat::WlSeat, wl_surface::WlSurface},
        },
        protocols::wp::viewporter::client::wp_viewport::WpViewport,
        protocols::xdg::shell::client::{
            xdg_popup::XdgPopup,
            xdg_positioner::{Anchor as Corner, ConstraintAdjustment, Gravity},
            xdg_surface::XdgSurface,
        },
        protocols_wlr::layer_shell::v1::client::zwlr_layer_surface_v1::ZwlrLayerSurfaceV1,
    },
    shell::{
        WaylandSurface,
        wlr_layer::{Anchor, Layer, LayerShell, LayerSurface, LayerSurfaceData},
        xdg::{
            XdgPositioner, XdgShell,
            popup::{Popup, PopupData},
        },
    },
    shm::Shm,
};

use super::{
    Place, Screen, View,
    sheet::Sheets,
    stretch::{Silent, Stretch, Stretches},
};
use crate::{text::Text, thing::Thing};

/// Whoever hears what the compositor says about them.
pub trait Listener:
    Dispatch<WlSurface, SurfaceData<()>>
    + Dispatch<ZwlrLayerSurfaceV1, LayerSurfaceData>
    + Dispatch<XdgSurface, PopupData>
    + Dispatch<XdgPopup, PopupData>
    + Dispatch<WpViewport, Silent>
    + 'static
{
}

impl<L> Listener for L where
    L: Dispatch<WlSurface, SurfaceData<()>>
        + Dispatch<ZwlrLayerSurfaceV1, LayerSurfaceData>
        + Dispatch<XdgSurface, PopupData>
        + Dispatch<XdgPopup, PopupData>
        + Dispatch<WpViewport, Silent>
        + 'static
{
}

/// Everything of ours that's on the screen.
pub struct Surfaces<L> {
    // What the compositor offers, kept by the library.
    pub makes: CompositorState,
    pub layers: LayerShell,
    pub popups: XdgShell,
    pub shm: Shm,
    /// Without it, everything is drawn in its real size.
    pub stretches: Option<Stretches>,
    /// Who hears about them.
    pub listener: QueueHandle<L>,
    /// Whose clicks can open a popup.
    pub seat: Option<WlSeat>,
    /// A popup comes after what it's on, and goes first.
    open: Vec<Open>,
}

struct Open {
    thing: Thing,
    place: Place,
    role: Role,
    /// How much room the compositor gives it, once it has said so.
    room: Option<(i32, i32)>,
    /// How it looks now.
    drawn: Option<Rc<View>>,
    /// What it's drawn on. The background doesn't keep them: it's as big as the screen, and never changes a bit at a time.
    sheets: Sheets,
    /// While it's only one colour.
    stretch: Option<Stretch>,
    /// Where it was, when it went to another edge. This stays until the new one is drawn, so the windows move only once.
    before: Option<LayerSurface>,
}

/// It's gone when this is dropped.
enum Role {
    Layer(LayerSurface),
    Popup(Popup),
}

impl<L: Listener> Surfaces<L> {
    pub fn new(
        makes: CompositorState,
        layers: LayerShell,
        popups: XdgShell,
        shm: Shm,
        stretches: Option<Stretches>,
        listener: QueueHandle<L>,
    ) -> Self {
        Self { makes, layers, popups, shm, stretches, listener, seat: None, open: Vec::new() }
    }

    pub fn thing(&self, surface: &WlSurface) -> Option<Thing> {
        self.open.iter().find(|open| open.role.surface() == surface).map(|open| open.thing)
    }

    /// The compositor says how much room there is for it. That can be for one that's going away.
    pub fn has_room(&mut self, surface: &WlSurface, room: (i32, i32)) {
        if let Some(open) = self.open.iter_mut().find(|open| open.role.surface() == surface) {
            open.room = Some(room);
        }
    }

    fn make(&self, thing: Thing, place: Place) -> Result<Role, Box<dyn Error>> {
        let surface = self.makes.create_surface(&self.listener);
        let layer = |on: Layer| {
            Role::Layer(self.layers.create_layer_surface(&self.listener, surface.clone(), on, Some(thing.name()), None))
        };
        let role = match place {
            Place::Behind => layer(Layer::Background),
            Place::Along { .. } => layer(Layer::Top),
            Place::Corner { .. } => layer(Layer::Overlay),
            Place::Over { thing: under, at, size, click } => {
                let under = self.open.iter().find(|open| open.thing == under).map(|open| &open.role);
                let (Some(Role::Layer(under)), Some(seat)) = (under, &self.seat) else {
                    return Err("there's nothing for it to be on".into());
                };
                let spot = self.spot(at, size)?;
                let popup = Popup::from_surface(None, &spot, &self.listener, surface, &self.popups)?;
                under.get_popup(popup.xdg_popup());
                // It's a menu, not a tooltip: it gets the keyboard, and a click elsewhere closes it.
                popup.xdg_popup().grab(seat, click);
                Role::Popup(popup)
            }
        };
        role.ask_for(place);
        // Nothing drawn yet: this asks the compositor how big it may be.
        role.surface().commit();
        Ok(role)
    }

    fn spot(&self, (x, y): (i32, i32), (width, height): (i32, i32)) -> Result<XdgPositioner, Box<dyn Error>> {
        let spot = XdgPositioner::new(&self.popups)?;
        spot.set_size(width, height);
        spot.set_anchor_rect(x, y, 1, 1);
        spot.set_anchor(Corner::TopLeft);
        spot.set_gravity(Gravity::BottomRight);
        let (flip, slide) = (
            ConstraintAdjustment::FlipX | ConstraintAdjustment::FlipY,
            ConstraintAdjustment::SlideX | ConstraintAdjustment::SlideY,
        );
        spot.set_constraint_adjustment(flip | slide);
        Ok(spot)
    }
}

impl<L: Listener> Screen for Surfaces<L> {
    fn open(&mut self, thing: Thing, place: Place) -> Result<Option<(i32, i32)>, Box<dyn Error>> {
        let at = self.open.iter().position(|open| open.thing == thing);
        if let Some(open) = at.map(|at| &mut self.open[at]).filter(|open| open.place.can_become(&place)) {
            open.place = place;
            return Ok(open.room.and_then(|room| place.size(room)));
        }
        let before = at.map(|at| self.open.remove(at)).and_then(|old| match old.role {
            Role::Layer(layer) if old.drawn.is_some() => Some(layer),
            // It never got drawn, so you still see the one before it. And two popups can't be open at once: the old one goes first.
            _ => old.before,
        });
        let role = self.make(thing, place)?;
        self.open.push(Open {
            thing,
            place,
            role,
            room: None,
            drawn: None,
            sheets: Sheets::default(),
            stretch: None,
            before,
        });
        Ok(None)
    }

    fn close(&mut self, thing: Thing) {
        self.open.retain(|open| open.thing != thing);
    }

    fn draw(&mut self, thing: Thing, view: View, text: &mut Text) -> Result<bool, Box<dyn Error>> {
        let open = self.open.iter_mut().find(|open| open.thing == thing).ok_or("it isn't open")?;
        if open.drawn.as_deref() == Some(&view) {
            return Ok(false);
        }
        // Together with the picture, so a panel and its room always change at the same time.
        open.role.ask_for(open.place);
        let (view, surface) = (Rc::new(view), open.role.surface());
        let stretches = self.stretches.as_ref().filter(|_| view.is_one_color());
        open.stretch =
            stretches.map(|stretches| open.stretch.take().unwrap_or_else(|| stretches.on(surface, &self.listener)));
        let sheet = match &open.stretch {
            Some(stretch) => {
                stretch.to(view.size);
                Rc::new(view.one_pixel())
            }
            None => view.clone(),
        };
        open.sheets.draw(&sheet, text, &self.shm)?.attach_to(surface)?;
        for area in view.different(open.drawn.as_deref()) {
            surface.damage_buffer(area.x, area.y, area.width, area.height);
        }
        surface.commit();
        if open.place == Place::Behind {
            open.sheets = Sheets::default();
        }
        (open.drawn, open.before) = (Some(view), None);
        Ok(true)
    }

    fn view(&self, thing: Thing) -> Option<&View> {
        self.open.iter().find(|open| open.thing == thing)?.drawn.as_deref()
    }
}

impl Role {
    fn surface(&self) -> &WlSurface {
        match self {
            Self::Layer(layer) => layer.wl_surface(),
            Self::Popup(popup) => popup.wl_surface(),
        }
    }

    /// Where it goes, and whether windows stay out of it. A popup said so when it was made.
    fn ask_for(&self, place: Place) {
        let Self::Layer(layer) = self else { return };
        match place {
            Place::Along { edge, thickness } => {
                layer.set_anchor(match edge {
                    Edge::Top => Anchor::TOP | Anchor::LEFT | Anchor::RIGHT,
                    Edge::Bottom => Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT,
                    Edge::Left => Anchor::LEFT | Anchor::TOP | Anchor::BOTTOM,
                    Edge::Right => Anchor::RIGHT | Anchor::TOP | Anchor::BOTTOM,
                });
                // 0 is as long as fits.
                let thick = thickness.unsigned_abs();
                let (width, height) = if edge.is_on_a_side() { (thick, 0) } else { (0, thick) };
                layer.set_size(width, height);
                layer.set_exclusive_zone(thickness);
            }
            Place::Corner { size: (width, height), margin, at_bottom } => {
                layer.set_anchor(Anchor::RIGHT | if at_bottom { Anchor::BOTTOM } else { Anchor::TOP });
                layer.set_size(width.unsigned_abs(), height.unsigned_abs());
                layer.set_margin(margin, margin, margin, margin);
            }
            Place::Behind | Place::Over { .. } => {
                layer.set_anchor(Anchor::all());
                // Under the bars too, not only in the room they leave.
                layer.set_exclusive_zone(-1);
            }
        }
    }
}
