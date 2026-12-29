use resvg::{
    render,
    tiny_skia::{Pixmap, Transform},
    usvg::{Options, Resolvers, Tree},
};

use crate::picture::{Area, Color, Picture};

/// A small drawing in one colour. The file says only its shape: the colour is whatever it's drawn with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Icon(&'static str);

impl Icon {
    pub const CLOSE: Self = Self(include_str!("../assets/icons/close.svg"));
    pub const DISPLAY: Self = Self(include_str!("../assets/icons/video-display.svg"));
    pub const FILE_NEW: Self = Self(include_str!("../assets/icons/document-new.svg"));
    pub const FILE_TEXT: Self = Self(include_str!("../assets/icons/text-x-generic.svg"));
    pub const FLOATING: Self = Self(include_str!("../assets/icons/floating.svg"));
    pub const FOLDER_NEW: Self = Self(include_str!("../assets/icons/folder-new.svg"));
    pub const TERMINAL: Self = Self(include_str!("../assets/icons/utilities-terminal.svg"));
    pub const TILED: Self = Self(include_str!("../assets/icons/tiled.svg"));
    pub const WARNING: Self = Self(include_str!("../assets/icons/warning.svg"));
    pub const WALLPAPER: Self = Self(include_str!("../assets/icons/preferences-desktop-wallpaper.svg"));

    /// As big as fits in this area.
    pub fn draw(self, area: Area, color: Color, on: &mut Picture) {
        let Some(shape) = self.shape(area.width, area.height) else { return };
        for (index, pixel) in shape.pixels().iter().enumerate() {
            let (x, y) = (index as i32 % area.width, index as i32 / area.width);
            on.mix(area.x + x, area.y + y, color, f32::from(pixel.alpha()) / 255.0);
        }
    }

    fn shape(self, width: i32, height: i32) -> Option<Pixmap> {
        let drawing = Tree::from_str(self.0, &Options::default(), &Resolvers::default()).ok()?;
        let mut shape = Pixmap::new(width.try_into().ok()?, height.try_into().ok()?)?;
        let (wide, tall) = (width as f32 / drawing.size().width(), height as f32 / drawing.size().height());
        render(&drawing, Transform::from_scale(wide, tall), &mut shape.as_mut());
        Some(shape)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_draws_something() {
        let all = [
            Icon::CLOSE,
            Icon::DISPLAY,
            Icon::FILE_NEW,
            Icon::FILE_TEXT,
            Icon::FOLDER_NEW,
            Icon::TERMINAL,
            Icon::WALLPAPER,
            Icon::WARNING,
        ];
        for icon in all {
            let shape = icon.shape(48, 48).expect("it's a drawing");
            assert!(shape.pixels().iter().filter(|pixel| pixel.alpha() > 200).count() > 20, "{icon:?}");
        }
    }
}
