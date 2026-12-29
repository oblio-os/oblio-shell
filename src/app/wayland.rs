// What the compositor tells us. The library does the work; these are the answers it asks for.

use std::{error::Error, time::Instant};

use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState},
    delegate_dispatch2, delegate_registry,
    output::{OutputHandler, OutputState},
    reexports::client::{
        Connection, QueueHandle,
        globals::GlobalList,
        protocol::{
            wl_keyboard::WlKeyboard,
            wl_output::{Transform, WlOutput},
            wl_pointer::WlPointer,
            wl_seat::WlSeat,
            wl_surface::WlSurface,
        },
    },
    reexports::protocols::wp::cursor_shape::v1::client::wp_cursor_shape_device_v1::{Shape, WpCursorShapeDeviceV1},
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::{
        Capability, SeatHandler, SeatState,
        keyboard::{KeyEvent, KeyboardHandler, Keysym, Modifiers, RawModifiers},
        pointer::{
            BTN_LEFT, BTN_RIGHT, PointerEvent, PointerEventKind, PointerHandler, cursor_shape::CursorShapeManager,
        },
    },
    shell::{
        WaylandSurface,
        wlr_layer::{LayerShell, LayerShellHandler, LayerSurface, LayerSurfaceConfigure},
        xdg::{
            XdgShell,
            popup::{Popup, PopupConfigure, PopupHandler},
            window::{Window, WindowConfigure, WindowHandler},
        },
    },
    shm::{Shm, ShmHandler},
};

use super::{
    act::{Event, Key},
    app::App,
};
use crate::{
    hand::Button,
    line::{Hears, Line},
    surface::{Stretches, Surfaces},
    world::World,
};

/// The shell on the real screen.
pub struct Wayland {
    pub app: App<Surfaces<Self>>,
    pub closed: bool,
    pub line: Line,
    mouse: Option<WlPointer>,
    keyboard: Option<WlKeyboard>,
    cursor: Cursor,
    // What the compositor offers, kept by the library.
    registry: RegistryState,
    screens: OutputState,
    seats: SeatState,
}

type Queue = QueueHandle<Wayland>;

impl Wayland {
    pub fn new(offers: &GlobalList, queue: &Queue) -> Result<Self, Box<dyn Error>> {
        let surfaces = Surfaces::new(
            CompositorState::bind(offers, queue)?,
            LayerShell::bind(offers, queue)
                .map_err(|_| "we can't draw a bar here: only the shell that oblio-session starts can")?,
            XdgShell::bind(offers, queue)?,
            Shm::bind(offers, queue)?,
            Stretches::new(offers, queue),
            queue.clone(),
        );
        Ok(Self {
            app: App::new(surfaces, Box::new(Instant::now)),
            closed: false,
            line: Line::new(offers, queue),
            mouse: None,
            keyboard: None,
            cursor: Cursor { shapes: CursorShapeManager::bind(offers, queue).ok(), ..Cursor::default() },
            registry: RegistryState::new(offers),
            screens: OutputState::new(offers, queue),
            seats: SeatState::new(offers, queue),
        })
    }

    /// Over something that you can click, the mouse is a hand.
    pub fn show_cursor(&mut self) {
        let shape = if self.app.is_on_something() { Shape::Pointer } else { Shape::Default };
        let Cursor { device: Some(device), came: Some(came), shown, .. } = &mut self.cursor else { return };
        if shown.replace(shape) != Some(shape) {
            device.set_shape(*came, shape);
        }
    }

    fn has_room(&mut self, surface: &WlSurface, room: (i32, i32)) {
        self.app.screen.has_room(surface, room);
        self.app.round();
    }
}

/// What the mouse looks like while it's on something of ours.
#[derive(Default)]
struct Cursor {
    /// Without these it stays as it is.
    shapes: Option<CursorShapeManager>,
    device: Option<WpCursorShapeDeviceV1>,
    /// The compositor's number for when the mouse came. From then on it's for us to say, and before that nobody did.
    came: Option<u32>,
    shown: Option<Shape>,
}

impl Hears for Wayland {
    fn line(&mut self) -> &mut Line {
        &mut self.line
    }

    fn the_world_is(&mut self, world: World) {
        self.app.the_world_is(world);
    }
}

impl PointerHandler for Wayland {
    fn pointer_frame(&mut self, _: &Connection, _: &Queue, _: &WlPointer, events: &[PointerEvent]) {
        for event in events {
            if let PointerEventKind::Enter { serial: number } = event.kind {
                (self.cursor.came, self.cursor.shown) = (Some(number), None);
            }
            // Nothing when it's one that we just closed. Leaving counts always.
            let thing = self.app.screen.thing(&event.surface);
            self.app.hear(match (&event.kind, thing) {
                (PointerEventKind::Leave { .. }, _) => Event::Leaves,
                (PointerEventKind::Enter { .. } | PointerEventKind::Motion { .. }, Some(thing)) => {
                    Event::Moves(thing, event.position)
                }
                (PointerEventKind::Press { button: which, serial: number, .. }, Some(_)) => {
                    Event::Press { button: button(*which), number: *number }
                }
                (PointerEventKind::Release { button: which, .. }, Some(_)) => Event::LetGo(button(*which)),
                _ => continue,
            });
        }
    }
}

fn button(number: u32) -> Button {
    match number {
        BTN_LEFT => Button::Left,
        BTN_RIGHT => Button::Right,
        _ => Button::Other(number),
    }
}

impl KeyboardHandler for Wayland {
    fn press_key(&mut self, _: &Connection, _: &Queue, _: &WlKeyboard, _: u32, key: KeyEvent) {
        self.app.hear(Event::Key(match key.keysym {
            Keysym::Escape => Key::Escape,
            Keysym::Return | Keysym::KP_Enter => Key::Enter,
            Keysym::Up => Key::Up,
            Keysym::Down => Key::Down,
            _ => return,
        }));
    }

    // Nothing to do for these yet.
    fn enter(&mut self, _: &Connection, _: &Queue, _: &WlKeyboard, _: &WlSurface, _: u32, _: &[u32], _: &[Keysym]) {}
    fn leave(&mut self, _: &Connection, _: &Queue, _: &WlKeyboard, _: &WlSurface, _: u32) {}
    fn repeat_key(&mut self, _: &Connection, _: &Queue, _: &WlKeyboard, _: u32, _: KeyEvent) {}
    fn release_key(&mut self, _: &Connection, _: &Queue, _: &WlKeyboard, _: u32, _: KeyEvent) {}
    fn update_modifiers(
        &mut self,
        _: &Connection,
        _: &Queue,
        _: &WlKeyboard,
        _: u32,
        _: Modifiers,
        _: RawModifiers,
        _: u32,
    ) {
    }
}

impl SeatHandler for Wayland {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seats
    }

    /// There's a mouse or a keyboard: listen to it.
    fn new_capability(&mut self, _: &Connection, queue: &Queue, seat: WlSeat, new: Capability) {
        let failed = match new {
            Capability::Pointer if self.mouse.is_none() => {
                let mouse = self.seats.get_pointer(queue, &seat);
                self.app.screen.seat = Some(seat);
                mouse
                    .map(|mouse| {
                        self.cursor.device =
                            self.cursor.shapes.as_ref().map(|shapes| shapes.get_shape_device(&mouse, queue));
                        self.mouse = Some(mouse);
                    })
                    .err()
                    .map(|error| error.to_string())
            }
            Capability::Keyboard if self.keyboard.is_none() => {
                let keyboard = self.seats.get_keyboard(queue, &seat, None);
                keyboard.map(|keyboard| self.keyboard = Some(keyboard)).err().map(|error| error.to_string())
            }
            _ => None,
        };
        if let Some(error) = failed {
            oblio_say::say!("can't use the {new:?}: {error}");
        }
    }

    fn remove_capability(&mut self, _: &Connection, _: &Queue, _: WlSeat, gone: Capability) {
        match gone {
            Capability::Pointer => {
                self.cursor.device.take().iter().for_each(WpCursorShapeDeviceV1::destroy);
                (self.cursor.came, self.cursor.shown) = (None, None);
                self.mouse.take().iter().for_each(WlPointer::release);
            }
            Capability::Keyboard => self.keyboard.take().iter().for_each(WlKeyboard::release),
            _ => {}
        }
    }

    fn new_seat(&mut self, _: &Connection, _: &Queue, _: WlSeat) {}
    fn remove_seat(&mut self, _: &Connection, _: &Queue, _: WlSeat) {}
}

impl LayerShellHandler for Wayland {
    fn configure(&mut self, _: &Connection, _: &Queue, layer: &LayerSurface, told: LayerSurfaceConfigure, _: u32) {
        let (width, height) = told.new_size;
        self.has_room(layer.wl_surface(), (width.try_into().unwrap_or(0), height.try_into().unwrap_or(0)));
    }

    fn closed(&mut self, _: &Connection, _: &Queue, _: &LayerSurface) {
        self.closed = true;
    }
}

impl PopupHandler for Wayland {
    fn configure(&mut self, _: &Connection, _: &Queue, popup: &Popup, told: PopupConfigure) {
        self.has_room(popup.wl_surface(), (told.width, told.height));
    }

    fn done(&mut self, _: &Connection, _: &Queue, popup: &Popup) {
        // It can be one that made way for another already.
        if self.app.screen.thing(popup.wl_surface()).is_some() {
            self.app.hear(Event::MenuGone);
        }
    }
}

impl ShmHandler for Wayland {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.app.screen.shm
    }
}

impl ProvidesRegistryState for Wayland {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }
    registry_handlers![OutputState, SeatState];
}

// The library wants this for popups too, but we have no windows.
impl WindowHandler for Wayland {
    fn request_close(&mut self, _: &Connection, _: &Queue, _: &Window) {}
    fn configure(&mut self, _: &Connection, _: &Queue, _: &Window, _: WindowConfigure, _: u32) {}
}

// Nothing to do for these yet.
impl CompositorHandler for Wayland {
    fn scale_factor_changed(&mut self, _: &Connection, _: &Queue, _: &WlSurface, _: i32) {}
    fn transform_changed(&mut self, _: &Connection, _: &Queue, _: &WlSurface, _: Transform) {}
    fn frame(&mut self, _: &Connection, _: &Queue, _: &WlSurface, _: u32) {}
    fn surface_enter(&mut self, _: &Connection, _: &Queue, _: &WlSurface, _: &WlOutput) {}
    fn surface_leave(&mut self, _: &Connection, _: &Queue, _: &WlSurface, _: &WlOutput) {}
}

impl OutputHandler for Wayland {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.screens
    }
    fn new_output(&mut self, _: &Connection, _: &Queue, _: WlOutput) {}
    fn update_output(&mut self, _: &Connection, _: &Queue, _: WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &Queue, _: WlOutput) {}
}

delegate_registry!(Wayland);
delegate_dispatch2!(Wayland);
