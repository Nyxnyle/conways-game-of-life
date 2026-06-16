use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Cell {
    pub x: i32,
    pub y: i32,
}

impl Cell {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CellChange {
    Born(Cell),
    Died(Cell),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Generation {
    pub alive: HashSet<Cell>,
    pub changes: Vec<CellChange>,
}

#[derive(Clone, Debug, Default)]
pub struct World {
    alive: HashSet<Cell>,
    age: u64,
}

impl World {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_cells(cells: impl IntoIterator<Item = Cell>) -> Self {
        Self {
            alive: cells.into_iter().collect(),
            age: 0,
        }
    }

    pub fn alive(&self) -> &HashSet<Cell> {
        &self.alive
    }

    pub fn age(&self) -> u64 {
        self.age
    }

    pub fn toggle(&mut self, cell: Cell) {
        if !self.alive.remove(&cell) {
            self.alive.insert(cell);
        }
    }

    pub fn clear(&mut self) {
        self.alive.clear();
        self.age = 0;
    }

    pub fn step(&mut self) -> Generation {
        let mut neighbor_counts: HashMap<Cell, u8> = HashMap::new();

        for &cell in &self.alive {
            for neighbor in neighbors(cell) {
                *neighbor_counts.entry(neighbor).or_default() += 1;
            }
        }

        let mut next = HashSet::new();

        for (cell, count) in neighbor_counts {
            if count == 3 || (count == 2 && self.alive.contains(&cell)) {
                next.insert(cell);
            }
        }

        let mut changes = Vec::new();
        for &cell in next.difference(&self.alive) {
            changes.push(CellChange::Born(cell));
        }
        for &cell in self.alive.difference(&next) {
            changes.push(CellChange::Died(cell));
        }
        changes.sort_by_key(|change| match change {
            CellChange::Born(cell) => (cell.y, cell.x, 0),
            CellChange::Died(cell) => (cell.y, cell.x, 1),
        });

        self.alive = next.clone();
        self.age += 1;

        Generation {
            alive: next,
            changes,
        }
    }
}

pub fn neighbors(cell: Cell) -> impl Iterator<Item = Cell> {
    (-1..=1).flat_map(move |dy| {
        (-1..=1).filter_map(move |dx| {
            if dx == 0 && dy == 0 {
                None
            } else {
                Some(Cell::new(cell.x + dx, cell.y + dy))
            }
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cells(items: &[(i32, i32)]) -> HashSet<Cell> {
        items.iter().map(|&(x, y)| Cell::new(x, y)).collect()
    }

    #[test]
    fn lonely_cell_dies() {
        let mut world = World::from_cells([Cell::new(0, 0)]);

        let generation = world.step();

        assert!(generation.alive.is_empty());
        assert_eq!(generation.changes, vec![CellChange::Died(Cell::new(0, 0))]);
        assert_eq!(world.age(), 1);
    }

    #[test]
    fn block_still_life_stays_stable() {
        let block = cells(&[(0, 0), (1, 0), (0, 1), (1, 1)]);
        let mut world = World::from_cells(block.clone());

        let generation = world.step();

        assert_eq!(generation.alive, block);
        assert!(generation.changes.is_empty());
    }

    #[test]
    fn blinker_oscillates_between_vertical_and_horizontal() {
        let mut world = World::from_cells([Cell::new(0, -1), Cell::new(0, 0), Cell::new(0, 1)]);

        assert_eq!(world.step().alive, cells(&[(-1, 0), (0, 0), (1, 0)]));
        assert_eq!(world.step().alive, cells(&[(0, -1), (0, 0), (0, 1)]));
    }

    #[test]
    fn glider_moves_diagonally_after_four_generations() {
        let mut world = World::from_cells([
            Cell::new(1, 0),
            Cell::new(2, 1),
            Cell::new(0, 2),
            Cell::new(1, 2),
            Cell::new(2, 2),
        ]);

        for _ in 0..4 {
            world.step();
        }

        assert_eq!(
            world.alive().clone(),
            cells(&[(2, 1), (3, 2), (1, 3), (2, 3), (3, 3)])
        );
    }
}
