use std::thread::{self, JoinHandle};

use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, SwashCache, Weight, Wrap, fontdb::Query};

use crate::{
    picture::{Area, Color, Picture},
    theme::Theme,
};

/// Writes text in the shell's font.
pub struct Text {
    font: String,
    size: i32,
    /// Finding every font on the computer takes a moment, so that happens on the side while we start.
    loading: Option<JoinHandle<Fonts>>,
    fonts: Option<Fonts>,
}

struct Fonts {
    all: FontSystem,
    letters: SwashCache,
    /// The name of the font, if it's installed. Otherwise it's whatever the system uses for text.
    family: Option<String>,
    /// How tall its capitals are, as a part of the font's size.
    capitals: f32,
}

impl Text {
    pub fn new() -> Self {
        let Theme { font, text_size: size, .. } = Theme::default();
        Self { font, size, loading: Some(thread::spawn(Fonts::load)), fonts: None }
    }

    /// From now on, everything is written in this font.
    pub fn choose(&mut self, font: &str, size: i32) {
        (self.font, self.size) = (font.to_owned(), size);
        if let Some(fonts) = &mut self.fonts {
            fonts.choose(font);
        }
    }

    fn fonts(&mut self) -> &mut Fonts {
        let (loading, font) = (&mut self.loading, &self.font);
        self.fonts.get_or_insert_with(|| {
            let mut fonts = loading.take().and_then(|fonts| fonts.join().ok()).unwrap_or_else(Fonts::load);
            fonts.choose(font);
            fonts
        })
    }

    /// How wide this is, in pixels.
    pub fn width(&mut self, text: &str) -> i32 {
        let size = self.size as f32;
        self.fonts().line(text, size, size).layout_runs().map(|run| run.line_w.ceil() as i32).max().unwrap_or(0)
    }

    /// One line, from the left of this area and in the middle of its height.
    pub fn write(&mut self, text: &str, area: Area, color: Color, on: &mut Picture) {
        let size = self.size as f32;
        let fonts = self.fonts();
        let mut line = fonts.line(text, size, area.height as f32);
        // Its capitals go in the middle, whatever room the font leaves above and below them.
        let Some((baseline, capitals)) = line
            .layout_runs()
            .next()
            .map(|run| (run.line_y, run.glyphs.first().map_or(0.0, |glyph| glyph.font_size * fonts.capitals)))
        else {
            return;
        };
        let down = ((area.height as f32 + capitals) / 2.0 - baseline).round() as i32;
        let [blue, green, red, solid] = color.0.to_le_bytes();
        let color = cosmic_text::Color::rgba(red, green, blue, solid);
        line.draw(&mut fonts.all, &mut fonts.letters, color, |x, y, width, height, color| {
            let [red, green, blue, solid] = color.as_rgba();
            let color = Color(u32::from_le_bytes([blue, green, red, solid]));
            on.fill(Area { x: area.x + x, y: area.y + down + y, width: width as i32, height: height as i32 }, color);
        });
    }
}

impl Fonts {
    fn load() -> Self {
        Self { all: FontSystem::new(), letters: SwashCache::new(), family: None, capitals: 0.7 }
    }

    fn choose(&mut self, name: &str) {
        // Some files have the whole family in one font, with a longer name.
        let names = [name.to_owned(), format!("{name} Variable")];
        let installed = |name: &String| {
            self.all.db().query(&Query { families: &[Family::Name(name)], ..Query::default() }).is_some()
        };
        self.family = names.into_iter().find(installed);
        if self.family.is_none() {
            eprintln!("the font {name} isn't installed, so you get another one");
        }

        // The only sure way to know which font we get is to write something with it.
        self.capitals = 0.7;
        let letter = self.line("H", 10.0, 10.0);
        let used = letter.layout_runs().next().and_then(|run| Some(run.glyphs.first()?.font_id));
        let capitals = used.and_then(|font| {
            let font = self.all.get_font(font, Weight::NORMAL)?;
            let about = font.metrics();
            Some(about.cap_height? / f32::from(about.units_per_em))
        });
        self.capitals = capitals.filter(|share| *share > 0.0).unwrap_or(0.7);
    }

    /// The same size in every font: what counts is how tall its capitals are, and usually that's 70%.
    fn line(&mut self, text: &str, size: f32, height: f32) -> Buffer {
        let size = (size * 0.7 / self.capitals).round().max(1.0);
        let family = self.family.as_deref().map_or(Family::SansSerif, Family::Name);
        let mut line = Buffer::new(&mut self.all, Metrics::new(size, height));
        line.set_wrap(Wrap::None);
        line.set_text(text, &Attrs::new().family(family), Shaping::Advanced, None);
        line.shape_until_scroll(&mut self.all, false);
        line
    }
}
