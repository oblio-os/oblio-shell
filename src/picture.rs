use std::sync::Arc;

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

    /// The part that's in both. It can be empty.
    pub fn and(self, other: Self) -> Self {
        let (x, y) = (self.x.max(other.x), self.y.max(other.y));
        let width = (self.x + self.width).min(other.x + other.width) - x;
        let height = (self.y + self.height).min(other.y + other.height) - y;
        Self { x, y, width: width.max(0), height: height.max(0) }
    }

    /// The smallest one with both in it.
    pub fn with(self, other: Self) -> Self {
        let (x, y) = (self.x.min(other.x), self.y.min(other.y));
        let width = (self.x + self.width).max(other.x + other.width) - x;
        let height = (self.y + self.height).max(other.y + other.height) - y;
        Self { x, y, width, height }
    }

    pub fn is_empty(self) -> bool {
        self.width <= 0 || self.height <= 0
    }
}

/// A picture that's ready to be shown, like the one of an app.
#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    width: i32,
    height: i32,
    /// Like the ones of `Picture`.
    pixels: Arc<[[u8; 4]]>,
}

impl Image {
    /// Nothing when there aren't as many pixels as it needs.
    pub fn new((width, height): (i32, i32), pixels: Vec<[u8; 4]>) -> Option<Self> {
        let is_right =
            width > 0 && height > 0 && usize::try_from(i64::from(width) * i64::from(height)) == Ok(pixels.len());
        is_right.then(|| Self { width, height, pixels: pixels.into() })
    }
}

/// Something to draw on.
pub struct Picture<'a> {
    width: i32,
    height: i32,
    /// Row by row from the top left: blue, green, red and how solid. The colours are already dimmed by how solid they are.
    pixels: &'a mut [[u8; 4]],
    /// Nothing gets drawn next to this.
    only: Area,
}

impl<'a> Picture<'a> {
    /// It starts with what's in the pixels already.
    pub fn new((width, height): (i32, i32), pixels: &'a mut [[u8; 4]]) -> Self {
        Self { width, height, pixels, only: Area { x: 0, y: 0, width, height } }
    }

    /// From now on, only what's in this area gets drawn.
    pub fn only_in(&mut self, area: Area) {
        self.only = self.area().and(area);
    }

    /// All of it.
    pub fn area(&self) -> Area {
        Area { x: 0, y: 0, width: self.width, height: self.height }
    }

    /// See-through again, where it gets drawn.
    pub fn clear(&mut self) {
        let Area { x, y, width, height } = self.only;
        for y in y..y + height {
            self.pixels[(y * self.width + x) as usize..][..width as usize].fill([0; 4]);
        }
    }

    /// Whether something here gets drawn at all.
    pub fn shows(&self, area: Area) -> bool {
        !self.only.and(area).is_empty()
    }

    pub fn fill(&mut self, area: Area, color: Color) {
        let area = area.and(self.only);
        let color = color.dimmed(1.0);
        for y in area.y..area.y + area.height {
            for pixel in &mut self.pixels[(y * self.width + area.x) as usize..][..area.width as usize] {
                *pixel = over(color, *pixel);
            }
        }
    }

    /// Put a colour on one pixel. `cover` is how much of the pixel it takes, from 0 to 1.
    pub fn mix(&mut self, x: i32, y: i32, color: Color, cover: f32) {
        self.put(x, y, color.dimmed(cover));
    }

    fn put(&mut self, x: i32, y: i32, pixel: [u8; 4]) {
        let Area { x: left, y: top, width, height } = self.only;
        if (left..left + width).contains(&x) && (top..top + height).contains(&y) {
            let under = &mut self.pixels[(y * self.width + x) as usize];
            *under = over(pixel, *under);
        }
    }

    /// From the top left of this area, in its own size. `solid` is how solid, from 0 to 1.
    pub fn image(&mut self, area: Area, image: &Image, solid: f32) {
        for (pixel, index) in image.pixels.iter().zip(0..) {
            let pixel = pixel.map(|part| (f32::from(part) * solid.clamp(0.0, 1.0)).round() as u8);
            self.put(area.x + index % image.width, area.y + index / image.width, pixel);
        }
    }

    /// A box with round corners, and a thin line just inside its edge.
    pub fn rounded_box(&mut self, area: Area, radius: i32, color: Color, line: Color) {
        let (width, height) = (area.width as f32, area.height as f32);
        let radius = (radius as f32).min(width / 2.0).min(height / 2.0);
        // Most of it has no corner and no line.
        let bend = radius.ceil() as i32 + 1;
        let middle = Area { y: area.y + bend, height: area.height - 2 * bend, x: area.x + 1, width: area.width - 2 };
        let middle = if middle.is_empty() { Area { height: 0, ..middle } } else { middle };
        self.fill(middle, color);
        // The middle of a pixel, counted from the middle of the box, and then past where a corner starts to bend.
        let past = |at: i32, length: f32| (at as f32 + 0.5 - length / 2.0).abs() - (length / 2.0 - radius);
        let seen = area.and(self.only);
        let (across, down) =
            (seen.x - area.x..seen.x - area.x + seen.width, seen.y - area.y..seen.y - area.y + seen.height);
        let is_done = |x: i32, y: i32| middle.contains(f64::from(area.x + x), f64::from(area.y + y));
        for (x, y) in down.flat_map(|y| across.clone().map(move |x| (x, y))).filter(|(x, y)| !is_done(*x, *y)) {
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
    /// The same one, with nothing shining through.
    pub fn solid(self) -> Self {
        Self(self.0 | 0xFF00_0000)
    }

    /// This part as solid as it is, from 0 to 1. For something that comes or goes.
    pub fn faded(self, part: f32) -> Self {
        let solid = ((self.0 >> 24) as f32 * part.clamp(0.0, 1.0)).round() as u32;
        Self(self.0 & 0x00FF_FFFF | solid << 24)
    }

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
        let mut picture = Picture::new((width, height), &mut pixels);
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
    fn only_a_part_of_it_can_be_drawn_and_thats_the_same_as_the_whole() {
        let whole = drawn(40, 30, 8, Color(0xFF884422));
        let part = Area { x: 3, y: 2, width: 20, height: 9 };
        let mut pixels = vec![[0; 4]; 40 * 30];
        let mut picture = Picture::new((40, 30), &mut pixels);
        picture.only_in(part);
        picture.rounded_box(picture.area(), 8, GREY, Color(0xFF884422));
        for (index, (pixel, whole)) in pixels.iter().zip(&whole).enumerate() {
            let is_in = part.contains((index % 40) as f64, (index / 40) as f64);
            assert_eq!(*pixel, if is_in { *whole } else { [0; 4] }, "at {index}");
        }
    }

    #[test]
    fn an_image_needs_all_its_pixels_and_can_be_faint() {
        assert!(Image::new((2, 2), vec![[9; 4]; 3]).is_none() && Image::new((-2, -2), vec![[9; 4]; 4]).is_none());
        let image = Image::new((2, 1), vec![[200, 100, 0, 200], [0; 4]]).unwrap();
        let mut pixels = vec![[0; 4]; 4];
        let mut picture = Picture::new((4, 1), &mut pixels);
        picture.image(Area { x: 1, y: 0, width: 2, height: 1 }, &image, 0.5);
        picture.image(Area { x: 3, y: 0, width: 2, height: 1 }, &image, 1.0);
        assert_eq!(pixels, [[0; 4], [100, 50, 0, 100], [0; 4], [200, 100, 0, 200]]);
    }

    #[test]
    fn drawing_outside_the_picture_does_nothing() {
        let mut pixels = vec![[0; 4]; 12];
        let mut picture = Picture::new((4, 3), &mut pixels);
        picture.fill(Area { x: -5, y: 2, width: 7, height: 9 }, GREY);
        picture.fill(Area { x: 9, y: -9, width: 7, height: 3 }, GREY);
        picture.rounded_box(Area { x: 3, y: -2, width: 8, height: 3 }, 0, GREY, Color(0));
        let solid: Vec<_> = (0..12).filter(|at| pixels[*at][3] == 255).collect();
        assert_eq!(solid, [3, 8, 9]);
    }
}
