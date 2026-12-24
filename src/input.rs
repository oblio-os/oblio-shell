// The mouse and the keyboard, when they're on something of ours.

use smithay_client_toolkit::{
    reexports::client::{
        Connection, Proxy, QueueHandle,
        protocol::{wl_keyboard::WlKeyboard, wl_pointer::WlPointer, wl_seat::WlSeat, wl_surface::WlSurface},
    },
    seat::{
        Capability, SeatHandler, SeatState,
        keyboard::{KeyEvent, KeyboardHandler, Keysym, Modifiers, RawModifiers},
        pointer::{BTN_RIGHT, PointerData, PointerEvent, PointerEventKind, PointerHandler},
    },
};

use crate::{desktop_menu::DESKTOP_MENU, menu::Click, shell::Shell};

type Queue = QueueHandle<Shell>;

impl PointerHandler for Shell {
    fn pointer_frame(&mut self, _: &Connection, queue: &Queue, mouse: &WlPointer, events: &[PointerEvent]) {
        for event in events {
            if event.surface == *self.background.surface() {
                self.on_background(event, queue, mouse);
            } else if self.menu.as_ref().is_some_and(|menu| event.surface == *menu.popup.wl_surface()) {
                self.on_menu(event);
            }
        }
    }
}

impl Shell {
    fn on_background(&mut self, event: &PointerEvent, queue: &Queue, mouse: &WlPointer) {
        let PointerEventKind::Press { button, serial: number, .. } = event.kind else { return };
        self.menu = None;
        let seat = mouse.data::<PointerData<()>>().map(|data| data.seat().clone());
        if let (BTN_RIGHT, Some(seat)) = (button, seat)
            && let Err(error) = self.open_menu(DESKTOP_MENU, &Click { seat, number, at: event.position }, queue)
        {
            eprintln!("can't open the menu: {error}");
        }
    }

    fn on_menu(&mut self, event: &PointerEvent) {
        let Some(menu) = &mut self.menu else { return };
        let changed = match event.kind {
            PointerEventKind::Enter { .. } | PointerEventKind::Motion { .. } => menu.mouse_at(Some(event.position)),
            PointerEventKind::Leave { .. } => menu.mouse_at(None),
            PointerEventKind::Press { .. } => {
                menu.press();
                false
            }
            PointerEventKind::Release { .. } => {
                if menu.release() {
                    self.choose();
                }
                false
            }
            PointerEventKind::Axis { .. } => false,
        };
        if changed {
            self.draw_menu();
        }
    }
}

impl KeyboardHandler for Shell {
    fn press_key(&mut self, _: &Connection, _: &Queue, _: &WlKeyboard, _: u32, key: KeyEvent) {
        let Some(menu) = &mut self.menu else { return };
        match key.keysym {
            Keysym::Escape => self.menu = None,
            Keysym::Return | Keysym::KP_Enter => self.choose(),
            Keysym::Down | Keysym::Up if menu.step(key.keysym == Keysym::Down) => self.draw_menu(),
            _ => {}
        }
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

impl SeatHandler for Shell {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seats
    }

    /// There's a mouse or a keyboard: listen to it.
    fn new_capability(&mut self, _: &Connection, queue: &Queue, seat: WlSeat, new: Capability) {
        let failed = match new {
            Capability::Pointer if self.mouse.is_none() => {
                self.seats.get_pointer(queue, &seat).map(|mouse| self.mouse = Some(mouse)).err().map(|e| e.to_string())
            }
            Capability::Keyboard if self.keyboard.is_none() => {
                let keyboard = self.seats.get_keyboard(queue, &seat, None);
                keyboard.map(|keyboard| self.keyboard = Some(keyboard)).err().map(|e| e.to_string())
            }
            _ => None,
        };
        if let Some(error) = failed {
            eprintln!("can't use the {new:?}: {error}");
        }
    }

    fn remove_capability(&mut self, _: &Connection, _: &Queue, _: WlSeat, gone: Capability) {
        match gone {
            Capability::Pointer => self.mouse.take().iter().for_each(WlPointer::release),
            Capability::Keyboard => self.keyboard.take().iter().for_each(WlKeyboard::release),
            _ => {}
        }
    }

    fn new_seat(&mut self, _: &Connection, _: &Queue, _: WlSeat) {}
    fn remove_seat(&mut self, _: &Connection, _: &Queue, _: WlSeat) {}
}
