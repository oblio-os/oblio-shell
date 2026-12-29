use oblio_settings::{PanelSettings, Theme};

use crate::{
    surface::{Place, Shape, View},
    theme::drawn,
};

/// A strip along a whole edge of the screen: the bar, or the dock. Nothing when it's switched off.
pub fn place(settings: &PanelSettings) -> Option<Place> {
    settings.show.then_some(Place::Along { edge: settings.edge, thickness: settings.size })
}

/// Without anything on it.
pub fn view(theme: &Theme, size: (i32, i32)) -> View {
    View { size, back: Shape::Fill(drawn(theme.surface)), parts: Vec::new() }
}
