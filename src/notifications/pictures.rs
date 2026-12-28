// The pictures that apps want to show, made ready in the size that we need.

use std::{
    env, fs,
    path::{Path, PathBuf},
};

use resvg::{
    render,
    tiny_skia::{Pixmap, Transform},
    usvg::{Options, Tree},
};

use super::card::{PICTURE, PICTURE_RADIUS};
use crate::picture::Image;

const SIGN: i32 = 16;
/// A bigger file or picture isn't one for a card.
const BIGGEST_FILE: u64 = 10 << 20;
const BIGGEST: i32 = 4096;

/// The icon with this name, or from this file. A program can have the name of its icon in its own file.
pub fn sign(name: &str) -> Option<Image> {
    let found = find(name).or_else(|| find(&icon_of(name)?))?;
    load(&found, SIGN, 0.0)
}

/// A picture from a file, or the icon with this name.
pub fn picture(name: &str) -> Option<Image> {
    load(&find(name)?, PICTURE, PICTURE_RADIUS as f32)
}

/// From pixels with 3 or 4 colours of a byte: red, green, blue, and how solid. `row` is how many bytes one row takes.
pub fn from_pixels((width, height): (i32, i32), row: i32, colors: i32, bytes: &[u8]) -> Option<Image> {
    let fits = |length: i32| (1..=BIGGEST).contains(&length);
    if !fits(width) || !fits(height) || !(3..=4).contains(&colors) || row < width * colors {
        return None;
    }
    let mut picture = Pixmap::new(width as u32, height as u32)?;
    let rows = picture.pixels_mut().chunks_exact_mut(width as usize);
    for (index, pixels) in rows.enumerate() {
        let start = index * row as usize;
        let bytes = bytes.get(start..start + (width * colors) as usize)?;
        for (pixel, bytes) in pixels.iter_mut().zip(bytes.chunks_exact(colors as usize)) {
            let solid = bytes.get(3).copied().unwrap_or(255);
            *pixel = resvg::tiny_skia::ColorU8::from_rgba(bytes[0], bytes[1], bytes[2], solid).premultiply();
        }
    }
    fit(&picture, PICTURE, PICTURE_RADIUS as f32)
}

fn load(file: &Path, size: i32, radius: f32) -> Option<Image> {
    // Something like /dev/zero never ends.
    fs::metadata(file).ok().filter(|about| about.is_file() && about.len() <= BIGGEST_FILE)?;
    let bytes = fs::read(file).ok()?;
    let picture = match file.extension()?.to_str()? {
        "svg" => {
            let drawing = Tree::from_data(&bytes, &Options::default(), &resvg::usvg::Resolvers::default()).ok()?;
            let (width, height) = (drawing.size().width(), drawing.size().height());
            let scale = size as f32 / width.min(height);
            let long = |side: f32| (side * scale).ceil().min(BIGGEST as f32) as u32;
            let mut picture = Pixmap::new(long(width), long(height))?;
            render(&drawing, Transform::from_scale(scale, scale), &mut picture.as_mut());
            picture
        }
        _ => Pixmap::decode_png(&bytes).ok()?,
    };
    fit(&picture, size, radius)
}

/// The middle of it as a square of this size, with round corners. Every pixel is the average of the ones that end up in it.
fn fit(picture: &Pixmap, size: i32, radius: f32) -> Option<Image> {
    let (width, height) = (picture.width() as usize, picture.height() as usize);
    let side = width.min(height);
    let (left, top) = ((width - side) / 2, (height - side) / 2);
    let from = |at: i32| at as usize * side / size as usize;
    let all = |at: i32| from(at)..from(at + 1).max(from(at) + 1);
    let mut pixels = Vec::with_capacity((size * size) as usize);
    for (x, y) in (0..size).flat_map(|y| (0..size).map(move |x| (x, y))) {
        let mut sum = [0; 4];
        for (x, y) in all(y).flat_map(|y| all(x).map(move |x| (x, y))) {
            let pixel = picture.pixel((left + x) as u32, (top + y) as u32)?;
            let parts = [pixel.blue(), pixel.green(), pixel.red(), pixel.alpha()];
            sum.iter_mut().zip(parts).for_each(|(sum, part)| *sum += u32::from(part));
        }
        let count = (all(x).len() * all(y).len()) as f32;
        let cover = corner(x, y, size, radius);
        pixels.push(sum.map(|sum| (sum as f32 / count * cover).round() as u8));
    }
    Image::new((size, size), pixels)
}

/// How much of this pixel is inside the round corners, from 0 to 1.
fn corner(x: i32, y: i32, size: i32, radius: f32) -> f32 {
    let half = size as f32 / 2.0;
    let past = |at: i32| ((at as f32 + 0.5 - half).abs() - (half - radius)).max(0.0);
    (radius - past(x).hypot(past(y)) + 0.5).clamp(0.0, 1.0)
}

/// The file with this icon: a whole path, or a name that programs put theirs under.
fn find(name: &str) -> Option<PathBuf> {
    let path = name.strip_prefix("file://").unwrap_or(name);
    if path.starts_with('/') {
        return Some(PathBuf::from(path)).filter(|path| path.is_file());
    }
    if name.is_empty() || name.contains('/') {
        return None;
    }
    // The first ones look best in our sizes.
    const SIZES: [&str; 7] = ["scalable", "48x48", "64x64", "128x128", "256x256", "32x32", "24x24"];
    let kinds =
        SIZES.iter().flat_map(|size| ["svg", "png"].map(|kind| format!("icons/hicolor/{size}/apps/{name}.{kind}")));
    let places: Vec<String> = kinds.chain([format!("pixmaps/{name}.svg"), format!("pixmaps/{name}.png")]).collect();
    shared().iter().flat_map(|folder| places.iter().map(|place| folder.join(place))).find(|path| path.is_file())
}

/// What the program with this name says its icon is.
fn icon_of(program: &str) -> Option<String> {
    if program.is_empty() || program.contains('/') {
        return None;
    }
    let names = [program.to_owned(), program.to_lowercase()];
    let file = shared()
        .iter()
        .flat_map(|folder| names.iter().map(|name| folder.join(format!("applications/{name}.desktop"))))
        .find_map(|file| fs::read_to_string(file).ok())?;
    file.lines().find_map(|line| Some(line.strip_prefix("Icon=")?.trim().to_owned()))
}

/// Where programs put things that others can use, your own ones first.
fn shared() -> Vec<PathBuf> {
    let set = |name| env::var(name).ok().filter(|value| !value.is_empty());
    let home = set("HOME").map(PathBuf::from);
    let mine = set("XDG_DATA_HOME").map(PathBuf::from).or_else(|| Some(home.as_ref()?.join(".local/share")));
    let all = set("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    let flatpak = home.map(|home| home.join(".local/share/flatpak/exports/share"));
    let flatpaks = flatpak.into_iter().chain([PathBuf::from("/var/lib/flatpak/exports/share")]);
    mine.into_iter().chain(all.split(':').map(PathBuf::from)).chain(flatpaks).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_picture_becomes_a_square_with_round_corners() {
        // Left half red, right half blue, and only the middle of it counts.
        let bytes: Vec<u8> =
            (0..100 * 60).flat_map(|at| if at % 100 < 50 { [255, 0, 0] } else { [0, 0, 255] }).collect();
        let image = from_pixels((100, 60), 300, 3, &bytes).unwrap();
        let mut pixels = vec![[0; 4]; (PICTURE * PICTURE) as usize];
        let mut on = crate::picture::Picture::new((PICTURE, PICTURE), &mut pixels);
        on.image(on.area(), &image, 1.0);
        let at = |x: i32, y: i32| pixels[(y * PICTURE + x) as usize];
        assert_eq!([at(0, 0), at(47, 47)], [[0; 4]; 2]);
        assert_eq!([at(10, 24), at(37, 24)], [[0, 0, 255, 255], [255, 0, 0, 255]]);
    }

    #[test]
    fn a_name_is_never_a_way_to_another_folder() {
        assert_eq!([find("../../../etc/passwd"), find(""), find("/nowhere/x.png")], [None, None, None]);
        assert!(icon_of("../x").is_none() && sign("a name that no program has").is_none());
        // This one is a file, but no picture.
        assert!(picture("/etc/passwd").is_none() && picture("/dev/zero").is_none());
    }
}
