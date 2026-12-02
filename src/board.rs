//! One side's 10×10 grid: ship placement and shooting rules.

use std::fmt;

use crate::rng::Rng;

pub const SIZE: usize = 10;

/// The four orthogonal directions, as `(column, row)` steps.
pub const DIRECTIONS: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// A cell of the grid: `col` 0..10 is `A`..`J`, `row` 0..10 is `1`..`10`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Coord {
    pub col: usize,
    pub row: usize,
}

impl Coord {
    /// The cell `(dc, dr)` away from this one, if it is still on the grid.
    pub fn offset(self, dc: isize, dr: isize) -> Option<Coord> {
        let col = self.col.checked_add_signed(dc)?;
        let row = self.row.checked_add_signed(dr)?;
        (col < SIZE && row < SIZE).then_some(Coord { col, row })
    }

    /// Every cell of the grid, row by row.
    pub fn all() -> impl Iterator<Item = Coord> {
        (0..SIZE).flat_map(|row| (0..SIZE).map(move |col| Coord { col, row }))
    }
}

impl fmt::Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", char::from(b'A' + self.col as u8), self.row + 1)
    }
}

/// Ships extend right (horizontal) or down (vertical) from their start cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShipKind {
    Carrier,
    Cruiser,
    Destroyer,
    Submarine,
    TorpedoBoat,
}

impl ShipKind {
    /// The fleet each side places, biggest first.
    pub const FLEET: [ShipKind; 5] = [
        ShipKind::Carrier,
        ShipKind::Cruiser,
        ShipKind::Destroyer,
        ShipKind::Submarine,
        ShipKind::TorpedoBoat,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ShipKind::Carrier => "Porte-avions",
            ShipKind::Cruiser => "Croiseur",
            ShipKind::Destroyer => "Contre-torpilleur",
            ShipKind::Submarine => "Sous-marin",
            ShipKind::TorpedoBoat => "Torpilleur",
        }
    }

    pub fn size(self) -> usize {
        match self {
            ShipKind::Carrier => 5,
            ShipKind::Cruiser => 4,
            ShipKind::Destroyer | ShipKind::Submarine => 3,
            ShipKind::TorpedoBoat => 2,
        }
    }
}

/// What a cell holds. `Ship` and `Hit` carry the index of the ship in the board's fleet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Water,
    Miss,
    Ship(usize),
    Hit(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShotResult {
    Miss,
    Hit,
    Sunk(ShipKind),
    AlreadyShot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlacementError {
    OutOfBounds,
    Overlap,
}

#[derive(Clone, Debug)]
struct Ship {
    kind: ShipKind,
    cells: Vec<Coord>,
    hits: usize,
}

impl Ship {
    fn is_sunk(&self) -> bool {
        self.hits == self.cells.len()
    }
}

#[derive(Clone, Debug)]
pub struct Board {
    cells: [[Cell; SIZE]; SIZE],
    ships: Vec<Ship>,
}

impl Board {
    pub fn empty() -> Self {
        Board {
            cells: [[Cell::Water; SIZE]; SIZE],
            ships: Vec::new(),
        }
    }

    /// A board holding the whole fleet at random, valid positions.
    pub fn random(rng: &mut Rng) -> Self {
        let mut board = Board::empty();
        for kind in ShipKind::FLEET {
            loop {
                let orientation = if rng.below(2) == 0 {
                    Orientation::Horizontal
                } else {
                    Orientation::Vertical
                };
                let start = Coord {
                    col: rng.below(SIZE),
                    row: rng.below(SIZE),
                };
                if board.place(kind, start, orientation).is_ok() {
                    break;
                }
            }
        }
        board
    }

    pub fn cell(&self, at: Coord) -> Cell {
        self.cells[at.row][at.col]
    }

    /// Places a ship if it fits inside the grid without overlapping another one.
    pub fn place(
        &mut self,
        kind: ShipKind,
        start: Coord,
        orientation: Orientation,
    ) -> Result<(), PlacementError> {
        let (dc, dr) = match orientation {
            Orientation::Horizontal => (1, 0),
            Orientation::Vertical => (0, 1),
        };
        let cells = (0..kind.size() as isize)
            .map(|i| start.offset(dc * i, dr * i))
            .collect::<Option<Vec<_>>>()
            .ok_or(PlacementError::OutOfBounds)?;
        if cells.iter().any(|&c| self.cell(c) != Cell::Water) {
            return Err(PlacementError::Overlap);
        }
        let id = self.ships.len();
        for c in &cells {
            self.cells[c.row][c.col] = Cell::Ship(id);
        }
        self.ships.push(Ship {
            kind,
            cells,
            hits: 0,
        });
        Ok(())
    }

    pub fn shoot(&mut self, at: Coord) -> ShotResult {
        match self.cell(at) {
            Cell::Water => {
                self.cells[at.row][at.col] = Cell::Miss;
                ShotResult::Miss
            }
            Cell::Ship(id) => {
                self.cells[at.row][at.col] = Cell::Hit(id);
                let ship = &mut self.ships[id];
                ship.hits += 1;
                if ship.is_sunk() {
                    ShotResult::Sunk(ship.kind)
                } else {
                    ShotResult::Hit
                }
            }
            Cell::Miss | Cell::Hit(_) => ShotResult::AlreadyShot,
        }
    }

    /// The cells of the ship occupying `at` (empty if there is none).
    pub fn ship_cells_at(&self, at: Coord) -> &[Coord] {
        match self.cell(at) {
            Cell::Ship(id) | Cell::Hit(id) => &self.ships[id].cells,
            Cell::Water | Cell::Miss => &[],
        }
    }

    pub fn all_sunk(&self) -> bool {
        self.ships.iter().all(Ship::is_sunk)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(col: usize, row: usize) -> Coord {
        Coord { col, row }
    }

    #[test]
    fn placement_respects_bounds() {
        let mut board = Board::empty();
        let h = Orientation::Horizontal;
        let v = Orientation::Vertical;
        assert_eq!(
            board.place(ShipKind::Carrier, at(6, 0), h),
            Err(PlacementError::OutOfBounds)
        );
        assert_eq!(
            board.place(ShipKind::Carrier, at(0, 6), v),
            Err(PlacementError::OutOfBounds)
        );
        assert_eq!(board.place(ShipKind::Carrier, at(5, 0), h), Ok(()));
        assert_eq!(board.place(ShipKind::Cruiser, at(9, 6), v), Ok(()));
        // A failed placement leaves nothing behind.
        assert_eq!(board.cell(at(0, 6)), Cell::Water);
    }

    #[test]
    fn placement_rejects_overlap_but_allows_touching() {
        let mut board = Board::empty();
        board
            .place(ShipKind::Carrier, at(0, 0), Orientation::Horizontal)
            .unwrap();
        assert_eq!(
            board.place(ShipKind::Cruiser, at(2, 0), Orientation::Vertical),
            Err(PlacementError::Overlap)
        );
        assert_eq!(
            board.place(ShipKind::Cruiser, at(2, 1), Orientation::Vertical),
            Ok(())
        );
        assert_eq!(
            board.place(ShipKind::TorpedoBoat, at(5, 0), Orientation::Horizontal),
            Ok(())
        );
    }

    #[test]
    fn random_fleets_fit_without_overlap() {
        for seed in 0..500 {
            let board = Board::random(&mut Rng::from_seed(seed));
            assert_eq!(board.ships.len(), ShipKind::FLEET.len());
            let mut seen = Vec::new();
            for (ship, kind) in board.ships.iter().zip(ShipKind::FLEET) {
                assert_eq!(ship.kind, kind);
                assert_eq!(ship.cells.len(), kind.size());
                for &c in &ship.cells {
                    assert!(c.col < SIZE && c.row < SIZE);
                    assert!(!seen.contains(&c), "seed {seed}: overlap at {c}");
                    seen.push(c);
                }
                let in_a_line = ship.cells.iter().all(|c| c.row == ship.cells[0].row)
                    || ship.cells.iter().all(|c| c.col == ship.cells[0].col);
                assert!(in_a_line);
            }
            let ship_cells = Coord::all()
                .filter(|&c| matches!(board.cell(c), Cell::Ship(_)))
                .count();
            assert_eq!(ship_cells, 17);
        }
    }

    #[test]
    fn shooting_reports_miss_hit_repeat_and_sunk() {
        let mut board = Board::empty();
        board
            .place(ShipKind::TorpedoBoat, at(0, 0), Orientation::Horizontal)
            .unwrap();
        board
            .place(ShipKind::Destroyer, at(0, 2), Orientation::Vertical)
            .unwrap();
        assert_eq!(board.shoot(at(5, 5)), ShotResult::Miss);
        assert_eq!(board.shoot(at(5, 5)), ShotResult::AlreadyShot);
        assert_eq!(board.shoot(at(0, 0)), ShotResult::Hit);
        assert_eq!(board.shoot(at(0, 0)), ShotResult::AlreadyShot);
        assert!(!board.all_sunk());
        assert_eq!(
            board.shoot(at(1, 0)),
            ShotResult::Sunk(ShipKind::TorpedoBoat)
        );
        assert!(!board.all_sunk());
        assert_eq!(board.shoot(at(0, 2)), ShotResult::Hit);
        assert_eq!(board.shoot(at(0, 3)), ShotResult::Hit);
        assert_eq!(board.shoot(at(0, 4)), ShotResult::Sunk(ShipKind::Destroyer));
        assert!(board.all_sunk());
        assert_eq!(
            board.ship_cells_at(at(0, 3)),
            &[at(0, 2), at(0, 3), at(0, 4)]
        );
        assert!(board.ship_cells_at(at(5, 5)).is_empty());
    }

    #[test]
    fn coord_display_and_offset() {
        assert_eq!(at(0, 4).to_string(), "A5");
        assert_eq!(at(9, 9).to_string(), "J10");
        assert_eq!(at(0, 0).offset(-1, 0), None);
        assert_eq!(at(9, 9).offset(0, 1), None);
        assert_eq!(at(3, 3).offset(1, -1), Some(at(4, 2)));
        assert_eq!(Coord::all().count(), SIZE * SIZE);
    }
}
