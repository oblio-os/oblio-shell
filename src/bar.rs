use oblio_settings::Theme;

use crate::{
    action::Action,
    panel,
    picture::{Area, Color},
    surface::{Part, Shape, View},
    theme::{drawn, faint},
    world::{Ask, World},
};

/// How solid a dot is, from 0 to 255: normally, and with the mouse on it.
const DOT: [u32; 2] = [0x55, 0xAA];

/// The bar: a dot for each desktop, from where it starts. The one that you see is longer, and has the accent colour. `on` is the dot
/// under the mouse.
pub fn view(theme: &Theme, world: &World, on: Option<usize>, size: (i32, i32)) -> View {
    let stands = size.1 > size.0;
    let thickness = size.0.min(size.1);
    let (dot, long, gap) = (thickness / 4, thickness * 5 / 8, thickness / 4);
    // Along the bar and across it. On a side of the screen it goes down.
    let area = |along: i32, length: i32, across: i32, width: i32| match stands {
        true => Area { x: across, y: along, width, height: length },
        false => Area { x: along, y: across, width: length, height: width },
    };

    let mut end = 0;
    let parts = (1..=world.desktops).zip(0..).map(|(desktop, index)| {
        let is_seen = desktop == world.on_screen;
        let length = if is_seen { long } else { dot };
        // What you can click has no holes, and goes on to the edges of the screen: there you can't miss it.
        let start = end;
        let from = if index == 0 { gap * 2 } else { start + gap / 2 };
        end = from + length + gap - gap / 2;
        let color = if is_seen { drawn(theme.accent) } else { faint(theme, DOT[usize::from(on == Some(index))]) };
        let shape = Shape::Box { radius: dot, color, line: Color(0) };
        Part {
            area: area(start, end - start, 0, thickness),
            shows: vec![(area(from, length, (thickness - dot) / 2, dot), shape)],
            does: Some(Action::Ask(Ask::GoTo(desktop))),
            menu: None,
        }
    });
    let parts = parts.collect();
    View { parts, ..panel::view(theme, size) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZES: [(i32, i32); 5] = [(1000, 24), (1000, 35), (1000, 56), (35, 600), (56, 600)];

    fn dots(on_screen: u32, size: (i32, i32)) -> View {
        view(&Theme::default(), &World { desktops: 5, on_screen, ..World::default() }, None, size)
    }

    /// Where this one starts and ends along the bar.
    fn along(view: &View, dot: usize) -> (i32, i32) {
        let area = view.parts[dot].area;
        if view.size.1 > view.size.0 { (area.y, area.y + area.height) } else { (area.x, area.x + area.width) }
    }

    #[test]
    fn theres_no_hole_between_the_dots_or_next_to_them() {
        for size in SIZES {
            let view = dots(2, size);
            let thickness = size.0.min(size.1);
            assert_eq!(along(&view, 0).0, 0);
            for dot in 0..5 {
                let (part, shown) = (view.parts[dot].area, view.parts[dot].shows[0].0);
                assert_eq!((part.x.min(part.y), part.width.min(part.height).max(thickness)), (0, thickness));
                assert!(part.contains(shown.x.into(), shown.y.into()));
                assert!(part.contains((shown.x + shown.width - 1).into(), (shown.y + shown.height - 1).into()));
                if dot > 0 {
                    assert_eq!(along(&view, dot - 1).1, along(&view, dot).0);
                    // And what you see is as far apart everywhere.
                    let before = view.parts[dot - 1].shows[0].0;
                    let apart = (shown.x - before.x - before.width).max(shown.y - before.y - before.height);
                    assert_eq!(apart, thickness / 4);
                }
            }
        }
    }

    /// The one that you see is longer, so the others move. Otherwise a second click would go somewhere else.
    #[test]
    fn what_you_click_is_still_under_the_mouse_after_it() {
        for (size, from, to) in SIZES.iter().flat_map(|size| (0..25).map(move |both| (*size, both / 5, both % 5))) {
            let ((start, end), (new_start, new_end)) =
                (along(&dots(from + 1, size), to as usize), along(&dots(to + 1, size), to as usize));
            assert!(new_start <= start && new_end >= end, "from {from} to {to} in {size:?}");
        }
    }
}
