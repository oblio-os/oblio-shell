use std::error::Error;

use smithay_client_toolkit::{
    reexports::{
        client::{QueueHandle, protocol::wl_seat::WlSeat},
        protocols::xdg::shell::client::xdg_positioner::{Anchor, ConstraintAdjustment, Gravity},
    },
    shell::xdg::{XdgPositioner, popup::Popup},
    shm::Shm,
};

use super::layout::{Layout, PADDING, Row, icon_in, line_in, text_in};
use crate::{
    picture::{Color, Picture},
    settings::Settings,
    shell::Shell,
    text::Text,
};

/// An open menu. It closes when it's dropped.
pub struct Menu {
    pub popup: Popup,
    layout: Layout,
    /// The row you're on, with the mouse or the arrow keys. It has the accent colour.
    on: Option<usize>,
    /// The row the mouse is on, and whether you're pressing a button there.
    mouse: Option<usize>,
    pressed: bool,
    /// The compositor said where it goes, so it can be drawn.
    placed: bool,
}

/// The click that opened it. The compositor only lets a menu open because of one.
pub struct Click {
    pub seat: WlSeat,
    pub number: u32,
    /// Where it was on the background.
    pub at: (f64, f64),
}

impl Shell {
    /// Open a menu with these rows where you clicked on the background.
    pub fn open_menu(
        &mut self,
        rows: &'static [Row],
        click: &Click,
        queue: &QueueHandle<Self>,
    ) -> Result<(), Box<dyn Error>> {
        // Two can't be open at once, and the old one goes first.
        self.menu = None;
        let layout = Layout::new(rows, |text| self.text.width(text));

        // Its top left corner is at the mouse. Without room there, it opens to the other side, or moves until it fits.
        let spot = XdgPositioner::new(&self.popups)?;
        spot.set_size(layout.width, layout.height);
        spot.set_anchor_rect(click.at.0 as i32, click.at.1 as i32, 1, 1);
        spot.set_anchor(Anchor::TopLeft);
        spot.set_gravity(Gravity::BottomRight);
        let (flip, slide) = (
            ConstraintAdjustment::FlipX | ConstraintAdjustment::FlipY,
            ConstraintAdjustment::SlideX | ConstraintAdjustment::SlideY,
        );
        spot.set_constraint_adjustment(flip | slide);

        let surface = self.surfaces.create_surface(queue);
        let popup = Popup::from_surface(None, &spot, queue, surface, &self.popups)?;
        self.background.layer.get_popup(popup.xdg_popup());
        // It's a menu, not a tooltip: it gets the keyboard, and a click elsewhere closes it.
        popup.xdg_popup().grab(&click.seat, click.number);
        // Nothing drawn yet: this asks the compositor where it goes.
        popup.wl_surface().commit();
        self.menu = Some(Menu { popup, layout, on: None, mouse: None, pressed: false, placed: false });
        Ok(())
    }

    /// You chose what you're on: the menu closes, and then it happens.
    pub fn choose(&mut self) {
        let row = self.menu.as_ref().and_then(|menu| menu.layout.rows.get(menu.on?).copied());
        if let Some(Row::Choice { text, .. }) = row {
            self.menu = None;
            println!("{text}: this doesn't do anything yet");
        }
    }

    /// Draw the menu again, if it's open and has its place.
    pub fn draw_menu(&mut self) {
        let Some(menu) = self.menu.as_ref().filter(|menu| menu.placed) else { return };
        if let Err(error) = menu.draw(&self.settings, &mut self.text, &self.shm) {
            eprintln!("can't draw the menu: {error}");
        }
    }
}

impl Menu {
    pub fn placed(&mut self) {
        self.placed = true;
    }

    /// The mouse is here now, or it left. Returns whether the menu looks different. While the mouse stays on one row, the arrow
    /// keys can go to another.
    pub fn mouse_at(&mut self, at: Option<(f64, f64)>) -> bool {
        let row = at.and_then(|(x, y)| self.layout.choice_at(x, y));
        if row == self.mouse {
            return false;
        }
        self.mouse = row;
        self.go_to(row)
    }

    pub fn press(&mut self) {
        self.pressed = true;
    }

    /// You let go of the button. Returns whether that chooses something: not when you slid off the rows, and not when the button
    /// went down before the menu was there.
    pub fn release(&mut self) -> bool {
        let pressed = std::mem::take(&mut self.pressed);
        if pressed && self.mouse.is_some() {
            self.on = self.mouse;
        }
        pressed && self.mouse.is_some()
    }

    pub fn step(&mut self, down: bool) -> bool {
        self.go_to(self.layout.next(self.on, down))
    }

    fn go_to(&mut self, row: Option<usize>) -> bool {
        let changed = self.on != row;
        self.on = row;
        changed
    }

    fn draw(&self, settings: &Settings, text: &mut Text, shm: &Shm) -> Result<(), Box<dyn Error>> {
        let (theme, radius) = (&settings.theme, settings.menu.corner_radius);
        let size = (self.layout.width, self.layout.height);
        Picture::show(size, self.popup.wl_surface(), shm, |picture| {
            picture.rounded_box(picture.area(), radius, theme.surface, theme.line());
            for (index, row, area) in self.layout.areas() {
                let Row::Choice { icon, text: label } = row else {
                    picture.fill(line_in(area), theme.line());
                    continue;
                };
                let (mut icon_color, mut text_color) = (theme.text_dim, theme.text);
                if self.on == Some(index) {
                    // Its corners follow the menu's.
                    picture.rounded_box(area, (radius - PADDING).max(0), theme.accent, Color(0));
                    (icon_color, text_color) = (theme.on_accent(), theme.on_accent());
                }
                icon.draw(icon_in(area), icon_color, picture);
                text.write(label, text_in(area), text_color, picture);
            }
        })
    }
}
