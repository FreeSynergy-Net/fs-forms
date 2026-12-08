//! The height that is left in a column of a page: a block that fills the page (`empty = "keep"` in the contract: a month, a week)
//! gets the page minus what stands above it, or its end is below the fold.
//!
//! Pattern: Value Object (a running allotment: [`Room::offer`] for the next part, [`Room::take`] for what it drew).

use fs_components::blinc::layout::div::Div;
use fs_components::blinc::layout::prelude::RenderTree;

use crate::draw::MIN_H;
use crate::empty_page;
use crate::parts::Part;

/// The space between two parts of a column.
pub(crate) const GAP: f32 = 16.0;

/// The parts of a column `width` wide and `high` tall, drawn by `draw` in the room each one gets, in their order.
pub(crate) fn column(
    parts: &[Part],
    (width, high): (f32, f32),
    draw: impl Fn(&Part, (f32, f32)) -> Div,
) -> Vec<Div> {
    let mut room = Room::new(high, GAP);
    empty_page::state_built_last(parts, |part| {
        let size = (width, room.offer());
        if empty_page::stands_above_a_kept_block(parts, part) {
            // measured on a drawing of its own: a drawn element with a live area fills one tree only
            room.take(tall(&draw(part, size), width));
        }
        draw(part, size)
    })
}

/// How tall a drawn part is in a column `width` wide, as the layout of the window will say.
fn tall(built: &Div, width: f32) -> f32 {
    let mut tree = RenderTree::from_element(built);
    tree.compute_layout(width, f32::MAX);
    tree.root()
        .and_then(|root| tree.get_bounds(root))
        .map_or(0.0, |at| at.height)
}

/// The room of one column.
#[derive(Clone, Copy, Debug)]
struct Room {
    high: f32,
    used: f32,
    gap: f32,
}

impl Room {
    /// A column `high` pixels tall with `gap` between its parts.
    fn new(high: f32, gap: f32) -> Self {
        Self {
            high,
            used: 0.0,
            gap,
        }
    }

    /// The height of the next part: what is left; when less than [`MIN_H`] is left the part is below the fold anyway and gets the
    /// whole page, which the column scrolls to.
    fn offer(self) -> f32 {
        let left = self.high - self.used;
        if left >= MIN_H { left } else { self.high }
    }

    /// A part `high` pixels tall was drawn.
    fn take(&mut self, high: f32) {
        if high > 0.0 {
            self.used += high + self.gap;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Room;

    #[test]
    fn the_next_part_gets_what_is_left_and_a_part_below_the_fold_the_whole_page() {
        let mut room = Room::new(680.0, 16.0);
        assert!((room.offer() - 680.0).abs() < f32::EPSILON);
        room.take(28.0);
        assert!((room.offer() - 636.0).abs() < f32::EPSILON);
        room.take(636.0);
        assert!((room.offer() - 680.0).abs() < f32::EPSILON);
    }
}
