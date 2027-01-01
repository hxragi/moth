#[derive(Debug, Clone)]
pub struct SplitMix64(u64);

impl SplitMix64 {
    pub const fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub const fn next_value(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut value = self.0;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        value ^ (value >> 31)
    }

    pub const fn next_value_non_zero(&mut self) -> u64 {
        loop {
            let value = self.next_value();
            if value != 0 {
                return value;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::prng::SplitMix64;

    #[test]
    fn same_seed_is_deterministic() {
        let mut a = SplitMix64::new(42);
        let mut b = SplitMix64::new(42);
        for _ in 0..16 {
            assert_eq!(a.next_value(), b.next_value());
        }
    }

    #[test]
    fn different_seeds_produce_different_values() {
        let mut a = SplitMix64::new(42);
        let mut b = SplitMix64::new(52);
        assert_ne!(a.next_value(), b.next_value());
    }

    #[test]
    fn consecutive_values_differ() {
        let mut rng = SplitMix64::new(0);
        let first = rng.next_value();
        let second = rng.next_value();
        assert_ne!(first, second);
    }

    #[test]
    fn next_value_non_zero_returns_non_zero() {
        let mut rng = SplitMix64::new(0);
        for _ in 0..128 {
            assert_ne!(rng.next_value_non_zero(), 0);
        }
    }

    #[test]
    fn next_value_non_zero_skips_zero_value() {
        let zero_seed = 0_u64.wrapping_sub(0x9e37_79b9_7f4a_7c15);
        let mut base = SplitMix64::new(zero_seed);
        assert_eq!(base.next_value(), 0);
        let value = base.next_value();
        assert_ne!(value, 0);

        let mut base = SplitMix64::new(zero_seed);
        assert_eq!(base.next_value_non_zero(), value);
    }
}
