//! Tiny deterministic PRNG for the skeleton.
//!
//! This is a splitmix64 → xoshiro256** pair, chosen because:
//! - No external dependencies (engine compiles offline).
//! - Bit-exact reproducible across platforms for any given seed.
//! - Passes BigCrush — good enough for Monte Carlo research.
//!
//! When we wire up the real `rand` crate in a follow-up PR the public API
//! here can stay the same (`Rng::next_u64`, `Rng::next_f64_unit`) so call
//! sites don't need to change.

pub struct Rng {
    state: [u64; 4],
}

impl Rng {
    pub fn seed_from_u64(seed: u64) -> Self {
        // SplitMix64 to diffuse the seed into the 4-word state.
        let mut z = seed;
        let mut state = [0u64; 4];
        for slot in state.iter_mut() {
            z = z.wrapping_add(0x9E3779B97F4A7C15);
            let mut x = z;
            x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94D049BB133111EB);
            *slot = x ^ (x >> 31);
        }
        Self { state }
    }

    /// xoshiro256** core.
    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        let result = self.state[1]
            .wrapping_mul(5)
            .rotate_left(7)
            .wrapping_mul(9);
        let t = self.state[1] << 17;
        self.state[2] ^= self.state[0];
        self.state[3] ^= self.state[1];
        self.state[1] ^= self.state[2];
        self.state[0] ^= self.state[3];
        self.state[2] ^= t;
        self.state[3] = self.state[3].rotate_left(45);
        result
    }

    /// Uniform sample in the half-open interval `[0.0, 1.0)`.
    #[inline]
    pub fn next_f64_unit(&mut self) -> f64 {
        // 53 bits of mantissa → unbiased uniform in [0,1).
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_produces_same_stream() {
        let mut a = Rng::seed_from_u64(42);
        let mut b = Rng::seed_from_u64(42);
        for _ in 0..1000 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn different_seeds_diverge() {
        let mut a = Rng::seed_from_u64(1);
        let mut b = Rng::seed_from_u64(2);
        let mut diffs = 0;
        for _ in 0..32 {
            if a.next_u64() != b.next_u64() {
                diffs += 1;
            }
        }
        assert!(diffs > 20, "seeds should produce mostly different streams");
    }

    #[test]
    fn uniform_stays_in_unit_interval() {
        let mut r = Rng::seed_from_u64(7);
        for _ in 0..10_000 {
            let x = r.next_f64_unit();
            assert!((0.0..1.0).contains(&x));
        }
    }
}
