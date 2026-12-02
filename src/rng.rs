//! A tiny pseudo-random number generator (splitmix64), so the game needs no crate.

use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;

pub struct Rng(u64);

impl Rng {
    /// A generator with a fixed seed: same seed, same sequence (used by tests).
    pub fn from_seed(seed: u64) -> Self {
        Rng(seed)
    }

    /// A generator seeded from the standard library's per-process random keys.
    pub fn from_entropy() -> Self {
        Rng::from_seed(RandomState::new().hash_one(0u64))
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..n`. `n` must not be zero.
    pub fn below(&mut self, n: usize) -> usize {
        debug_assert!(n > 0);
        ((u128::from(self.next_u64()) * n as u128) >> 64) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_sequence() {
        let (mut a, mut b) = (Rng::from_seed(7), Rng::from_seed(7));
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn below_stays_in_range_and_covers_it() {
        let mut rng = Rng::from_seed(1);
        let mut seen = [false; 10];
        for _ in 0..1000 {
            let n = rng.below(10);
            assert!(n < 10);
            seen[n] = true;
        }
        assert!(seen.iter().all(|&s| s));
    }
}
