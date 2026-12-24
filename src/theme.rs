use crate::picture::Color;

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
    /// Thin lines, around a surface and between the parts of it: a little of the text's colour, so you see them on any surface.
    pub fn line(&self) -> Color {
        Color(self.text.0 & 0x00FFFFFF | 0x17000000)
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
