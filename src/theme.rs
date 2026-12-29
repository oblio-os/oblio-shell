//! What the shell makes of the colours and the font in [theme]. Which ones those are, is only in the settings.

use oblio_settings::Theme;

use crate::{picture::Color, text::Style};

/// The way pictures want it: solid, until something makes it `faded`.
pub fn drawn(oblio_settings::Color(rgb): oblio_settings::Color) -> Color {
    Color(0xFF00_0000 | rgb)
}

pub fn text_style(theme: &Theme) -> Style {
    Style { font: theme.font.clone(), size: theme.text_size }
}

/// The colour of text, but this solid: from 0 to 255. You see it on any surface that you can read text on.
pub fn faint(theme: &Theme, solid: u32) -> Color {
    Color(theme.text.0 | solid.min(0xFF) << 24)
}

/// What lies on a surface: a button, or the room for a picture. `lit` is from 0 to 1, with the mouse on it.
pub fn card(theme: &Theme, lit: f32) -> Color {
    faint(theme, (13.0 + 2.0 * lit).round() as u32)
}

/// Something that you only see with the mouse on it.
pub fn hover(theme: &Theme, lit: f32) -> Color {
    faint(theme, (15.0 * lit).round() as u32)
}

/// Around something that's really wrong.
pub fn danger() -> Color {
    Color(0xFFFF8A8D)
}

/// Thin lines, around a surface and between the parts of it.
pub fn thin_line(theme: &Theme) -> Color {
    faint(theme, 0x17)
}

/// Text on the accent colour: dark or white, whichever you can read.
pub fn on_accent(theme: &Theme) -> Color {
    let [blue, green, red, _] = theme.accent.0.to_le_bytes().map(|part| {
        let part = f32::from(part) / 255.0;
        if part <= 0.03928 { part / 12.92 } else { ((part + 0.055) / 1.055).powf(2.4) }
    });
    let brightness = 0.2126 * red + 0.7152 * green + 0.0722 * blue;
    if brightness > 0.45 { Color(0xFF1A1A1D) } else { Color(0xFFFFFFFF) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// They look like they always did in Oblio, and these are the numbers of that.
    #[test]
    fn the_shades_are_text_that_you_mostly_see_through() {
        let theme = Theme::default();
        assert_eq!(drawn(theme.surface), Color(0xFF1C1C20));
        assert_eq!(thin_line(&theme), Color(0x17F2F2F5));
        assert_eq!([0.0, 1.0].map(|lit| card(&theme, lit)), [Color(0x0DF2F2F5), Color(0x0FF2F2F5)]);
        assert_eq!([0.0, 1.0].map(|lit| hover(&theme, lit)), [Color(0x00F2F2F5), Color(0x0FF2F2F5)]);
        assert_eq!(faint(&theme, 1000), Color(0xFFF2F2F5));
    }

    #[test]
    fn you_can_read_text_on_any_accent_colour() {
        let on = |rgb| on_accent(&Theme { accent: oblio_settings::Color(rgb), ..Theme::default() });
        let (dark, white) = (Color(0xFF1A1A1D), Color(0xFFFFFFFF));
        assert_eq!([0xE6C784, 0xFFFFFF, 0x00FF00].map(on), [dark; 3]);
        assert_eq!([0x3366FF, 0x000000, 0x8A2020].map(on), [white; 3]);
    }
}
