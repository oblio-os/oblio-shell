use crate::thing::Thing;

/// Where something goes. The compositor does the rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// Behind everything, over the whole screen.
    Behind,
    /// Along a whole edge of the screen. Windows stay out of it.
    Along { edge: Edge, thickness: i32 },
    /// On the right, at the top or at the bottom, this far from the edges. It's over everything, and next to the bars.
    Corner { size: (i32, i32), margin: i32, at_bottom: bool },
    /// Over another one, with its top left corner here. Without room, it opens to the other side, or moves until it fits. It gets the
    /// keyboard, and closes when you click somewhere else. That's only allowed right after a click, so this says which one it was.
    Over { thing: Thing, at: (i32, i32), size: (i32, i32), click: u32 },
}

/// An edge of the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

impl Edge {
    pub fn is_on_a_side(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
}

impl Place {
    /// How big it is, when the compositor gives it this much room.
    pub fn size(&self, (width, height): (i32, i32)) -> Option<(i32, i32)> {
        let size = match *self {
            Self::Behind => (width, height),
            Self::Along { edge, thickness } if edge.is_on_a_side() => (thickness, height),
            Self::Along { thickness, .. } => (width, thickness),
            Self::Corner { size, .. } | Self::Over { size, .. } => size,
        };
        Some(size).filter(|(width, height)| *width > 0 && *height > 0)
    }

    /// Whether something here can go there and stay the same one. Otherwise it takes a new one.
    pub fn can_become(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Along { edge, .. }, Self::Along { edge: other, .. }) => edge == other,
            (Self::Corner { .. }, Self::Corner { .. }) => true,
            _ => self == other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: (i32, i32) = (1000, 600);

    #[test]
    fn it_takes_its_room_in_its_own_way() {
        let along = |edge| Place::Along { edge, thickness: 40 };
        let over = Place::Over { thing: Thing::Bar, at: (5, 5), size: (100, 200), click: 1 };
        let sizes = [Place::Behind, along(Edge::Top), along(Edge::Left), over].map(|place| place.size(ROOM));
        assert_eq!(sizes, [Some(ROOM), Some((1000, 40)), Some((40, 600)), Some((100, 200))]);
        // The compositor hasn't said it yet.
        assert_eq!([Place::Behind, along(Edge::Right)].map(|place| place.size((0, 0))), [None, None]);
    }

    #[test]
    fn only_with_another_size_it_can_stay_the_same_one() {
        let along = |edge, thickness| Place::Along { edge, thickness };
        let over = |click| Place::Over { thing: Thing::Bar, at: (5, 5), size: (100, 200), click };
        assert!(along(Edge::Top, 40).can_become(&along(Edge::Top, 50)));
        assert!(!along(Edge::Top, 40).can_become(&along(Edge::Left, 40)));
        let corner = |width| Place::Corner { size: (width, 50), margin: 10, at_bottom: false };
        assert!(corner(100).can_become(&corner(200)) && !corner(100).can_become(&Place::Behind));
        assert!(over(1).can_become(&over(1)) && !over(1).can_become(&over(2)));
        assert!(!Place::Behind.can_become(&over(1)));
    }
}
