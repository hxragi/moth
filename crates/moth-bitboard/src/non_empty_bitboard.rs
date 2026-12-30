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
    fn lsb_index_returns_lowest_set_bit() {
        let Some(bb) = NonEmptyBitboard::new(0b1010_0000) else {
            panic!("expected non-empty bitboard");
        };
        assert_eq!(bb.lsb_index(), 5);
    }

    #[test]
    fn lsb_index_accepts_upper_bound() {
        let Some(bb) = NonEmptyBitboard::new(1_u64 << 63) else {
            panic!("expected non-empty bitboard");
        };
        assert_eq!(bb.lsb_index(), 63);
    }

    #[test]
    fn msb_index_returns_lower_bound() {
        let Some(bb) = NonEmptyBitboard::new(1) else {
            panic!("expected non-empty bitboard");
        };
        assert_eq!(bb.msb_index(), 0);
    }

    #[test]
    fn msb_index_returns_highest_set_bit() {
        let Some(bb) = NonEmptyBitboard::new(0b1010_0000) else {
            panic!("expected non-empty bitboard");
        };
        assert_eq!(bb.msb_index(), 7);
    }

    #[test]
    fn msb_index_accepts_upper_bound() {
        let Some(bb) = NonEmptyBitboard::new(1_u64 << 63) else {
            panic!("expected non-empty bitboard");
        };
        assert_eq!(bb.msb_index(), 63);
    }

    #[test]
    fn without_lsb_clears_lowest_set_bit() {
        let Some(bb) = NonEmptyBitboard::new(0b1010_0100) else {
            panic!("expected non-empty bitboard");
        };
        assert_eq!(bb.without_lsb(), Bitboard::from_bits(0b1010_0000));
    }

    #[test]
    fn without_lsb_single_bit_becomes_empty() {
        let Some(bb) = NonEmptyBitboard::new(1_u64 << 4) else {
            panic!("expected non-empty bitboard");
        };
        assert_eq!(bb.without_lsb(), Bitboard::EMPTY);
    }

    #[test]
    fn hash_differs_for_different_values() {
        let Some(a) = NonEmptyBitboard::new(1) else {
            panic!("expected non-empty bitboard");
        };
        let Some(b) = NonEmptyBitboard::new(2) else {
            panic!("expected non-empty bitboard");
        };

        let mut h1 = RecordingHasher(0);
        a.hash(&mut h1);

        let mut h2 = RecordingHasher(0);
        b.hash(&mut h2);

        assert_ne!(h1.finish(), h2.finish());
    }

    #[test]
    fn debug_formats_without_panic() {
        let Some(bb) = NonEmptyBitboard::new(1) else {
            panic!("expected non-empty bitboard");
        };
        let mut buf = [0u8; 64];
        assert_ne!(debug_to_slice(bb, &mut buf), "");
    }
}
