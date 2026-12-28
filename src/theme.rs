use crate::{picture::Color, text::Style};

/// How everything in the shell looks: [theme] in the settings. The compositor uses the same values for title bars and borders.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    /// Everything that stands out.
    pub accent: Color,
    /// Behind everything.
    pub background: Color,
    /// What menus are made of, and later the bar and the dock.
    pub surface: Color,
    pub text: Color,
    /// Less important than text, like the icon in front of it.
    pub text_dim: Color,
    pub font: String,
    pub text_size: i32,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            accent: Color(0xFFE6C784),
            background: Color(0xFF2B3A55),
            surface: Color(0xFF1C1C20),
            text: Color(0xFFF2F2F5),
            text_dim: Color(0xFF9B9BA5),
            font: String::from("Inter"),
            text_size: 13,
        }
    }
}

impl Theme {
    pub fn text_style(&self) -> Style {
        Style { font: self.font.clone(), size: self.text_size }
    }

    /// The colour of text, but this solid: from 0 to 255. You see it on any surface that you can read text on.
    pub fn faint(&self, solid: u32) -> Color {
        Color(self.text.0 & 0x00FFFFFF | solid.min(0xFF) << 24)
    }

    /// What lies on a surface: a button, or the room for a picture. `lit` is from 0 to 1, with the mouse on it.
    pub fn card(&self, lit: f32) -> Color {
        self.faint((13.0 + 2.0 * lit).round() as u32)
    }

    /// Something that you only see with the mouse on it.
    pub fn hover(&self, lit: f32) -> Color {
        self.faint((15.0 * lit).round() as u32)
    }

    /// Around something that's really wrong.
    pub fn danger(&self) -> Color {
        Color(0xFFFF8A8D)
    }

    /// Thin lines, around a surface and between the parts of it.
    pub fn line(&self) -> Color {
        self.faint(0x17)
    }

    /// Text on the accent colour: dark or white, whichever you can read.
    pub fn on_accent(&self) -> Color {
        let [blue, green, red, _] = self.accent.0.to_le_bytes().map(|part| {
            let part = f32::from(part) / 255.0;
            if part <= 0.03928 { part / 12.92 } else { ((part + 0.055) / 1.055).powf(2.4) }
        });
        let brightness = 0.2126 * red + 0.7152 * green + 0.0722 * blue;
        if brightness > 0.45 { Color(0xFF1A1A1D) } else { Color(0xFFFFFFFF) }
    }
}
