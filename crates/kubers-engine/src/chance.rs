//! Numbers by chance. None of them is a secret.

use std::hash::{BuildHasher, RandomState};

#[derive(Debug)]
pub(crate) struct Chance(u64);

impl Chance {
    pub(crate) fn new() -> Self {
        // The standard library's hashes begin at random. None may be zero.
        Self(RandomState::new().hash_one(()) | 1)
    }

    /// Any number at all.
    pub(crate) fn number(&mut self) -> u64 {
        // Marsaglia's xorshift, mixed as in his `xorshift64*`.
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    /// From 0 on and below 1.
    pub(crate) fn part(&mut self) -> f64 {
        let [.., a, b, c, d] = self.number().to_be_bytes();
        f64::from(u32::from_be_bytes([a, b, c, d])) / (f64::from(u32::MAX) + 1.0)
    }

    /// Between two numbers.
    pub(crate) fn between(&mut self, least: f64, most: f64) -> f64 {
        least + self.part() * (most - least)
    }

    /// The name of something that no other has.
    pub(crate) fn uuid(&mut self) -> u128 {
        /// What tells that it came about by chance.
        const KIND: u128 = 0x4000_8000_0000_0000_0000;
        const OF_KIND: u128 = 0xf000_c000_0000_0000_0000;
        let all = u128::from(self.number()) << 64 | u128::from(self.number());
        all & !OF_KIND | KIND
    }
}
