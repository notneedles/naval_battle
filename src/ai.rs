//! The computer's shooting strategy: hunt at random, then target around hits.

use crate::board::{Coord, DIRECTIONS};
use crate::rng::Rng;

pub struct Ai {
    /// Cells not shot yet; a cell leaves this list when it is chosen.
    untried: Vec<Coord>,
    /// Hits on ships that are not sunk yet.
    open_hits: Vec<Coord>,
}

impl Ai {
    pub fn new() -> Self {
        Ai {
            untried: Coord::all().collect(),
            open_hits: Vec::new(),
        }
    }

    /// Chooses the next cell to shoot, or `None` once every cell has been shot.
    pub fn next_shot(&mut self, rng: &mut Rng) -> Option<Coord> {
        // Untried neighbours of open hits; those extending a line of hits come first.
        let mut in_line = Vec::new();
        let mut adjacent = Vec::new();
        for &hit in &self.open_hits {
            for (dc, dr) in DIRECTIONS {
                let Some(next) = hit.offset(dc, dr) else {
                    continue;
                };
                if !self.untried.contains(&next) {
                    continue;
                }
                let behind = hit.offset(-dc, -dr);
                if behind.is_some_and(|b| self.open_hits.contains(&b)) {
                    in_line.push(next);
                } else {
                    adjacent.push(next);
                }
            }
        }
        let pool = [&in_line, &adjacent, &self.untried]
            .into_iter()
            .find(|pool| !pool.is_empty())?;
        let target = pool[rng.below(pool.len())];
        self.untried.retain(|&c| c != target);
        Some(target)
    }

    pub fn record_hit(&mut self, at: Coord) {
        self.open_hits.push(at);
    }

    /// Forgets the hits on a ship that was just sunk.
    pub fn record_sunk(&mut self, ship: &[Coord]) {
        self.open_hits.retain(|c| !ship.contains(c));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Board, ShotResult};

    /// Lets the AI shoot at a random board until it has no cells left.
    /// Returns the shots in order and how many it took to sink the fleet.
    fn play_out(seed: u64) -> (Vec<Coord>, usize) {
        let mut rng = Rng::from_seed(seed);
        let mut board = Board::random(&mut rng);
        let mut ai = Ai::new();
        let mut shots = Vec::new();
        let mut sunk_after = None;
        while let Some(shot) = ai.next_shot(&mut rng) {
            shots.push(shot);
            match board.shoot(shot) {
                ShotResult::Hit => ai.record_hit(shot),
                ShotResult::Sunk(_) => ai.record_sunk(board.ship_cells_at(shot)),
                ShotResult::Miss => {}
                ShotResult::AlreadyShot => panic!("seed {seed}: {shot} shot twice"),
            }
            if sunk_after.is_none() && board.all_sunk() {
                sunk_after = Some(shots.len());
            }
        }
        (shots, sunk_after.expect("fleet not sunk after 100 shots"))
    }

    #[test]
    fn never_repeats_and_covers_the_whole_board() {
        for seed in 0..200 {
            let (shots, _) = play_out(seed);
            assert_eq!(shots.len(), 100);
            for (i, a) in shots.iter().enumerate() {
                assert!(!shots[..i].contains(a), "seed {seed}: {a} repeated");
            }
        }
    }

    #[test]
    fn targeting_beats_pure_random_shooting() {
        // Random shooting needs about 95 shots on average to sink everything.
        let total: usize = (0..200).map(|seed| play_out(seed).1).sum();
        let average = total / 200;
        assert!(average < 75, "average {average} shots");
    }

    #[test]
    fn shoots_next_to_an_open_hit() {
        let mut rng = Rng::from_seed(3);
        let mut ai = Ai::new();
        let hit = Coord { col: 4, row: 4 };
        ai.untried.retain(|&c| c != hit);
        ai.record_hit(hit);
        let next = ai.next_shot(&mut rng).unwrap();
        assert_eq!(next.col.abs_diff(4) + next.row.abs_diff(4), 1);
    }
}
