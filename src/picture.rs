use std::error::Error;

use smithay_client_toolkit::{
    reexports::client::protocol::{wl_shm::Format, wl_surface::WlSurface},
    shm::{Shm, slot::SlotPool},
};

/// A colour with how solid it is, as 0xAARRGGBB: 0xFF000000 is solid black, and 0x80000000 lets half through.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color(pub u32);

/// A part of a picture, in pixels from its top left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Area {
    pub fn contains(&self, x: f64, y: f64) -> bool {
        let within = |at: f64, start: i32, length: i32| at >= f64::from(start) && at < f64::from(start + length);
        within(x, self.x, self.width) && within(y, self.y, self.height)
    }
}

/// Something to draw on.
pub struct Picture<'a> {
    width: i32,
    height: i32,
    /// Row by row from the top left: blue, green, red and how solid. The colours are already dimmed by how solid they are.
    pixels: &'a mut [[u8; 4]],
}

impl Picture<'_> {
    /// Draw a picture and give it to the compositor.
    pub fn show(
        (width, height): (i32, i32),
        on: &WlSurface,
        shm: &Shm,
        draw: impl FnOnce(&mut Picture),
    ) -> Result<(), Box<dyn Error>> {
        // Memory that the compositor can read too. We let go of it right away, and it's gone once the compositor has read it.
        let mut memory = SlotPool::new(usize::try_from(width)? * usize::try_from(height)? * 4, shm)?;
        let (ours, bytes) = memory.create_buffer(width, height, width * 4, Format::Argb8888)?;
        let pixels = bytes.as_chunks_mut().0;
        // It can start with anything in it.
        pixels.fill([0; 4]);
        draw(&mut Picture { width, height, pixels });
        ours.attach_to(on)?;
        on.damage_buffer(0, 0, width, height);
        on.commit();
        Ok(())
    }

    /// All of it.
    pub fn area(&self) -> Area {
        Area { x: 0, y: 0, width: self.width, height: self.height }
    }

    pub fn fill(&mut self, area: Area, color: Color) {
        let from = |start: i32, end: i32| start.clamp(0, end) as usize;
        let across = from(area.x, self.width)..from(area.x + area.width, self.width);
        for y in from(area.y, self.height)..from(area.y + area.height, self.height) {
            for pixel in &mut self.pixels[y * self.width as usize..][across.clone()] {
                *pixel = over(color.dimmed(1.0), *pixel);
            }
        }
    }

    /// Put a colour on one pixel. `cover` is how much of the pixel it takes, from 0 to 1.
    pub fn mix(&mut self, x: i32, y: i32, color: Color, cover: f32) {
        if (0..self.width).contains(&x) && (0..self.height).contains(&y) {
            let pixel = &mut self.pixels[(y * self.width + x) as usize];
            *pixel = over(color.dimmed(cover), *pixel);
        }
    }

    /// A box with round corners, and a thin line just inside its edge.
    pub fn rounded_box(&mut self, area: Area, radius: i32, color: Color, line: Color) {
        let (width, height) = (area.width as f32, area.height as f32);
        let radius = (radius as f32).min(width / 2.0).min(height / 2.0);
        // The middle of a pixel, counted from the middle of the box, and then past where a corner starts to bend.
        let past = |at: i32, length: f32| (at as f32 + 0.5 - length / 2.0).abs() - (length / 2.0 - radius);
        for (x, y) in (0..area.height).flat_map(|y| (0..area.width).map(move |x| (x, y))) {
            let (past_x, past_y) = (past(x, width), past(y, height));
            // How far it is inside the edge. Half a pixel on both sides of the edge makes the corner smooth.
            let inside = radius - past_x.max(0.0).hypot(past_y.max(0.0)) - past_x.max(past_y).min(0.0);
            let in_box = (inside + 0.5).clamp(0.0, 1.0);
            let past_line = (inside - 0.5).clamp(0.0, 1.0);
            self.mix(area.x + x, area.y + y, color, in_box);
            self.mix(area.x + x, area.y + y, line, in_box - past_line);
        }
    }
}

impl Color {
    /// As a pixel, when it covers only a part of it (0 to 1).
    fn dimmed(self, part: f32) -> [u8; 4] {
        let [blue, green, red, solid] = self.0.to_le_bytes();
        let solid = f32::from(solid) / 255.0 * part;
        let dim = |color: u8| (f32::from(color) * solid).round() as u8;
        [dim(blue), dim(green), dim(red), (solid * 255.0).round() as u8]
    }
}

/// One pixel on top of another.
fn over(top: [u8; 4], under: [u8; 4]) -> [u8; 4] {
    let through = 255 - u32::from(top[3]);
    std::array::from_fn(|part| (u32::from(top[part]) + (u32::from(under[part]) * through + 127) / 255).min(255) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GREY: Color = Color(0xFF1C1C20);

    fn drawn(width: i32, height: i32, radius: i32, line: Color) -> Vec<[u8; 4]> {
        let mut pixels = vec![[0; 4]; (width * height) as usize];
        let mut picture = Picture { width, height, pixels: &mut pixels };
        picture.rounded_box(picture.area(), radius, GREY, line);
        pixels
    }

    #[test]
    fn a_box_is_solid_and_only_its_corners_are_cut_off() {
        let (width, height) = (60, 40);
        let pixels = drawn(width, height, 12, Color(0));
        let at = |x: i32, y: i32| pixels[(y * width + x) as usize];
        let solid = [0x20, 0x1C, 0x1C, 0xFF];
        for (x, y) in [(30, 20), (30, 0), (30, 39), (0, 20), (59, 20), (12, 0)] {
            assert_eq!(at(x, y), solid, "at {x},{y}");
        }
        for (x, y) in [(0, 0), (59, 0), (0, 39), (59, 39)] {
            assert_eq!(at(x, y), [0; 4], "at {x},{y}");
        }
        // The same on all sides, and smooth: some pixels of the bend are half covered.
        assert!((0..width).all(|x| (0..height).all(|y| at(x, y) == at(59 - x, y) && at(x, y) == at(x, 39 - y))));
        assert!(pixels.iter().any(|pixel| (1..255).contains(&pixel[3])));
        // Dimmed colours are never brighter than they are solid.
        assert!(pixels.iter().all(|[blue, green, red, solid]| blue.max(green).max(red) <= solid));
    }

    #[test]
    fn the_line_is_one_pixel_and_just_inside_the_edge() {
        let pixels = drawn(60, 40, 12, Color(0xFFFFFFFF));
        let row: Vec<_> = pixels[20 * 60..21 * 60].iter().map(|pixel| pixel[0]).collect();
        assert_eq!((row[0], row[1], row[58], row[59]), (0xFF, 0x20, 0x20, 0xFF));
    }

    #[test]
    fn a_corner_rounder_than_the_box_still_fits() {
        assert_eq!(drawn(10, 4, 50, Color(0))[2 * 10 + 5][3], 0xFF);
    }

    #[test]
    fn drawing_outside_the_picture_does_nothing() {
        let mut pixels = vec![[0; 4]; 12];
        let mut picture = Picture { width: 4, height: 3, pixels: &mut pixels };
        picture.fill(Area { x: -5, y: 2, width: 7, height: 9 }, GREY);
        picture.fill(Area { x: 9, y: -9, width: 7, height: 3 }, GREY);
        picture.rounded_box(Area { x: 3, y: -2, width: 8, height: 3 }, 0, GREY, Color(0));
        let solid: Vec<_> = (0..12).filter(|at| pixels[*at][3] == 255).collect();
        assert_eq!(solid, [3, 8, 9]);
    }
}
