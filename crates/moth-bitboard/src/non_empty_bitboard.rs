use core::num::NonZeroU64;

use crate::bitboard::Bitboard;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NonEmptyBitboard(NonZeroU64);

impl NonEmptyBitboard {
    pub const fn new(bits: u64) -> Option<Self> {
        match NonZeroU64::new(bits) {
            Some(nz) => Some(Self(nz)),
            None => None,
        }
    }

    pub const fn from_non_zero(bits: NonZeroU64) -> Self {
        Self(bits)
    }

    pub const fn bits(self) -> u64 {
        self.0.get()
    }

    pub const fn non_zero(self) -> NonZeroU64 {
        self.0
    }

    pub const fn as_bitboard(self) -> Bitboard {
        Bitboard::from_bits(self.0.get())
    }

    pub const fn lsb_index(self) -> u8 {
        #[allow(clippy::cast_possible_truncation)]
        {
            self.0.trailing_zeros() as u8
        }
    }

    pub const fn msb_index(self) -> u8 {
        #[allow(clippy::cast_possible_truncation)]
        {
            self.0.ilog2() as u8
        }
    }

    #[must_use]
    pub const fn without_lsb(self) -> Bitboard {
        let bits = self.0.get();
        Bitboard::from_bits(bits & (bits - 1))
    }
}

#[cfg(test)]
mod tests {
    use core::hash::{Hash, Hasher};

    use moth_test_utils::{fmt_utils::debug_to_slice, hash_utils::RecordingHasher};

    use crate::{bitboard::Bitboard, non_empty_bitboard::NonEmptyBitboard};

    #[test]
    fn new_returns_none_for_zero() {
        assert_eq!(NonEmptyBitboard::new(0), None);
    }

    #[test]
    fn new_returns_some_for_non_zero() {
        let bb = NonEmptyBitboard::new(0b1010);
        assert_eq!(bb.map(NonEmptyBitboard::bits), Some(0b1010));
    }

    #[test]
    fn from_non_zero_and_non_zero_roundtrip() {
        let nz = core::num::NonZeroU64::new(0b1100);
        assert_eq!(
            nz.map(NonEmptyBitboard::from_non_zero)
                .map(NonEmptyBitboard::non_zero),
            nz
        );
    }

    #[test]
    fn as_bitboard_preserves_bits() {
        assert_eq!(
            NonEmptyBitboard::new(0b1010_0101).map(NonEmptyBitboard::as_bitboard),
            Some(Bitboard::from_bits(0b1010_0101))
        );
    }

    #[test]
    fn lsb_index_returns_lowest_set_bit() {
        assert_eq!(
            NonEmptyBitboard::new(0b1010_0000).map(NonEmptyBitboard::lsb_index),
            Some(5)
        );
    }

    #[test]
    fn lsb_index_accepts_upper_bound() {
        assert_eq!(
            NonEmptyBitboard::new(1_u64 << 63).map(NonEmptyBitboard::lsb_index),
            Some(63)
        );
    }

    #[test]
    fn msb_index_returns_lower_bound() {
        assert_eq!(
            NonEmptyBitboard::new(1).map(NonEmptyBitboard::msb_index),
            Some(0)
        );
    }

    #[test]
    fn msb_index_returns_highest_set_bit() {
        assert_eq!(
            NonEmptyBitboard::new(0b1010_0000).map(NonEmptyBitboard::msb_index),
            Some(7)
        );
    }

    #[test]
    fn msb_index_accepts_upper_bound() {
        assert_eq!(
            NonEmptyBitboard::new(1_u64 << 63).map(NonEmptyBitboard::msb_index),
            Some(63)
        );
    }

    #[test]
    fn without_lsb_clears_lowest_set_bit() {
        assert_eq!(
            NonEmptyBitboard::new(0b1010_0100).map(NonEmptyBitboard::without_lsb),
            Some(Bitboard::from_bits(0b1010_0000))
        );
    }

    #[test]
    fn without_lsb_single_bit_becomes_empty() {
        assert_eq!(
            NonEmptyBitboard::new(1_u64 << 4).map(NonEmptyBitboard::without_lsb),
            Some(Bitboard::EMPTY)
        );
    }

    #[test]
    fn hash_differs_for_different_values() {
        let mut h1 = RecordingHasher(0);
        NonEmptyBitboard::new(1).hash(&mut h1);

        let mut h2 = RecordingHasher(0);
        NonEmptyBitboard::new(2).hash(&mut h2);

        assert_ne!(h1.finish(), h2.finish());
    }

    #[test]
    fn debug_formats_without_panic() {
        let mut buf = [0u8; 64];
        assert_ne!(debug_to_slice(NonEmptyBitboard::new(1), &mut buf), "");
    }
}
