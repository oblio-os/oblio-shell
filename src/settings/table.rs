use std::ops::RangeInclusive;

use toml_edit::{Item, TableLike};

use crate::picture::Color;

/// One table of the settings file, like [theme]. A setting that isn't in it gets its default. A value that makes no sense changes
/// nothing: it stays as it is now.
pub struct Table<'a> {
    name: &'a str,
    settings: Option<&'a dyn TableLike>,
}

impl<'a> Table<'a> {
    pub fn new(name: &'a str, item: Option<&'a Item>) -> Self {
        Self { name, settings: item.and_then(Item::as_table_like) }
    }

    pub fn value<T>(&self, name: &str, read: impl Fn(&Item) -> Option<T>, default: T, now: T) -> T {
        let Some(item) = self.settings.and_then(|settings| settings.get(name)) else { return default };
        read(item).unwrap_or_else(|| {
            let (table, value) = (self.name, item.to_string());
            crate::say::say!("settings: {name} in [{table}] can't be {}, so it stays as it was", value.trim());
            now
        })
    }

    /// A number outside this range becomes the nearest one in it.
    pub fn number(&self, name: &str, range: RangeInclusive<i32>, default: i32, now: i32) -> i32 {
        let (least, most) = range.into_inner();
        self.value(name, |item| Some(item.as_integer()?.clamp(least.into(), most.into()) as i32), default, now)
    }

    pub fn color(&self, name: &str, default: Color, now: Color) -> Color {
        self.value(name, |item| color(item.as_str()?), default, now)
    }

    pub fn text(&self, name: &str, default: String, now: &str) -> String {
        self.value(name, |item| Some(item.as_str()?.to_owned()), default, now.to_owned())
    }
}

/// A colour the way people write it: "#e6c784".
fn color(text: &str) -> Option<Color> {
    let digits = text.strip_prefix('#').filter(|digits| digits.len() == 6)?;
    // `from_str_radix` would also take a plus sign.
    let digits = Some(digits).filter(|digits| digits.bytes().all(|digit| digit.is_ascii_hexdigit()))?;
    Some(Color(0xFF000000 | u32::from_str_radix(digits, 16).ok()?))
}
