use crate::life::Cell;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

pub fn cell_color(cell: Cell, generation: u64, neighbor_count: u8) -> Rgba {
    let phase = ((cell.x * 31 + cell.y * 17) as f32 * 0.017 + generation as f32 * 0.035).sin();
    let heat = (neighbor_count as f32 / 8.0).clamp(0.0, 1.0);

    Rgba {
        r: (0.28 + 0.52 * heat + 0.20 * phase).clamp(0.0, 1.0),
        g: (0.18 + 0.66 * (1.0 - (heat - 0.45).abs()) + 0.10 * -phase).clamp(0.0, 1.0),
        b: (0.36 + 0.46 * (1.0 - heat) + 0.18 * phase.cos()).clamp(0.0, 1.0),
        a: 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_are_normalized() {
        let color = cell_color(Cell::new(-12, 7), 42, 5);

        for channel in [color.r, color.g, color.b, color.a] {
            assert!((0.0..=1.0).contains(&channel));
        }
    }

    #[test]
    fn colors_shift_with_state() {
        let first = cell_color(Cell::new(2, 3), 1, 2);
        let second = cell_color(Cell::new(2, 3), 12, 6);

        assert_ne!(first, second);
    }
}
