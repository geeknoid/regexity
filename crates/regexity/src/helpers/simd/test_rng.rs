//! Deterministic PRNG for the SIMD property tests: [`Rng`].

/// A tiny deterministic xorshift PRNG so the property tests need no deps.
pub(super) struct Rng(pub(super) u64);

impl Rng {
    pub(super) fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    pub(super) fn byte(&mut self) -> u8 {
        (self.next() & 0xFF) as u8
    }
}
