use std::hash::{BuildHasher, RandomState};

/// SplitMix64, seeded from the operating system so that no two nodes send the
/// same packets.
pub struct Random(u64);

impl Random {
    /// The standard library seeds `RandomState` from the operating system, so
    /// it gives a fresh random number with no extra dependency.
    pub fn from_the_os() -> Random {
        Random(RandomState::new().hash_one(0))
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn next_u128(&mut self) -> u128 {
        (u128::from(self.next_u64()) << 64) | u128::from(self.next_u64())
    }

    /// A number from 0 to 99.
    pub fn percent(&mut self) -> u8 {
        (self.next_u64() % 100) as u8
    }
}
