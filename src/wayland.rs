// What the compositor tells us. The library does the work; these are the answers it asks for.

use smithay_client_toolkit::{
    compositor::CompositorHandler,
    delegate_dispatch2, delegate_registry,
    output::{OutputHandler, OutputState},
    reexports::client::{
        Connection, QueueHandle,
        protocol::{
            wl_output::{Transform, WlOutput},
            wl_surface::WlSurface,
        },
    },
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::SeatState,
    shell::{
        WaylandSurface,
        wlr_layer::{LayerShellHandler, LayerSurface, LayerSurfaceConfigure},
        xdg::{
            popup::{Popup, PopupConfigure, PopupHandler},
            window::{Window, WindowConfigure, WindowHandler},
        },
    },
    shm::{Shm, ShmHandler},
};

use crate::shell::Shell;

type Queue = QueueHandle<Shell>;

impl LayerShellHandler for Shell {
    fn configure(&mut self, _: &Connection, _: &Queue, layer: &LayerSurface, told: LayerSurfaceConfigure, _: u32) {
        let surface = layer.wl_surface();
        if surface == self.background.surface() {
            self.background.resize(told.new_size);
            self.draw_background();
        } else {
            self.bar.resize(surface, told.new_size);
            self.dock.resize(surface, told.new_size);
            self.draw_panels();
        }
    }

    fn closed(&mut self, _: &Connection, _: &Queue, _: &LayerSurface) {
        self.closed = true;
    }
}

impl PopupHandler for Shell {
    fn configure(&mut self, _: &Connection, _: &Queue, popup: &Popup, _: PopupConfigure) {
        if let Some(menu) = self.menu.as_mut().filter(|menu| menu.popup == *popup) {
            menu.placed();
            self.draw_menu();
        }
    }

    /// The compositor closed it: you clicked somewhere else.
    fn done(&mut self, _: &Connection, _: &Queue, popup: &Popup) {
        self.menu.take_if(|menu| menu.popup == *popup);
    }
}

impl ShmHandler for Shell {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

impl ProvidesRegistryState for Shell {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }
    registry_handlers![OutputState, SeatState];
}

// The library wants this for popups too, but we have no windows.
impl WindowHandler for Shell {
    fn request_close(&mut self, _: &Connection, _: &Queue, _: &Window) {}
    fn configure(&mut self, _: &Connection, _: &Queue, _: &Window, _: WindowConfigure, _: u32) {}
}

// Nothing to do for these yet.
impl CompositorHandler for Shell {
    fn scale_factor_changed(&mut self, _: &Connection, _: &Queue, _: &WlSurface, _: i32) {}
    fn transform_changed(&mut self, _: &Connection, _: &Queue, _: &WlSurface, _: Transform) {}
    fn frame(&mut self, _: &Connection, _: &Queue, _: &WlSurface, _: u32) {}
    fn surface_enter(&mut self, _: &Connection, _: &Queue, _: &WlSurface, _: &WlOutput) {}
    fn surface_leave(&mut self, _: &Connection, _: &Queue, _: &WlSurface, _: &WlOutput) {}
}

impl OutputHandler for Shell {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.screens
    }
    fn new_output(&mut self, _: &Connection, _: &Queue, _: WlOutput) {}
    fn update_output(&mut self, _: &Connection, _: &Queue, _: WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &Queue, _: WlOutput) {}
}

delegate_registry!(Shell);
delegate_dispatch2!(Shell);
