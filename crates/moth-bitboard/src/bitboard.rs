use core::num::NonZeroU64;

use crate::bit_iter::BitIter;

// TODO: refactor this type for remove other checks
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Bitboard(u64);

impl Bitboard {
    pub const EMPTY: Self = Self(0);
    pub const ALL: Self = Self(u64::MAX);

    const fn bit(index: u8) -> Option<u64> {
        1_u64.checked_shl(index as u32)
    }

    pub const fn from_bits(bits: u64) -> Self {
        Self(bits)
    }

    pub const fn bits(self) -> u64 {
        self.0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub const fn is_not_empty(self) -> bool {
        self.0 != 0
    }

    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    #[must_use]
    pub const fn intersect(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    #[must_use]
    pub const fn difference(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    #[must_use]
    pub const fn xor(self, other: Self) -> Self {
        Self(self.0 ^ other.0)
    }

    #[must_use]
    pub const fn complement(self) -> Self {
        Self(!self.0)
    }

    pub const fn from_index(index: u8) -> Option<Self> {
        match Self::bit(index) {
            Some(mask) => Some(Self(mask)),
            None => None,
        }
    }

    pub const fn contains_index(self, index: u8) -> bool {
        match Self::bit(index) {
            Some(mask) => (self.0 & mask) != 0,
            None => false,
        }
    }

    #[must_use]
    pub const fn with_index(self, index: u8) -> Self {
        match Self::bit(index) {
            Some(mask) => Self(self.0 | mask),
            None => self,
        }
    }

    #[must_use]
    pub const fn without_index(self, index: u8) -> Self {
        match Self::bit(index) {
            Some(mask) => Self(self.0 & !mask),
            None => self,
        }
    }

    pub const fn count(self) -> u32 {
        self.0.count_ones()
    }

    // TODO: make this normal
    pub const fn lsb_index(self) -> Option<u8> {
        match NonZeroU64::new(self.0) {
            Some(nz) =>
            {
                #[allow(clippy::cast_possible_truncation)]
                Some(nz.trailing_zeros() as u8)
            }
            None => None,
        }
    }

    // TODO: and this normal
    pub const fn msb_index(self) -> Option<u8> {
        match NonZeroU64::new(self.0) {
            Some(nz) =>
            {
                #[allow(clippy::cast_possible_truncation)]
                Some(nz.ilog2() as u8)
            }
            None => None,
        }
    }

    #[must_use]
    pub const fn without_lsb(self) -> Self {
        Self(self.0 & self.0.wrapping_sub(1))
    }

    pub const fn iter(self) -> BitIter {
        BitIter::new(self)
    }
}

#[cfg(test)]
mod tests {
    use core::hash::{Hash, Hasher};

    use moth_test_utils::{fmt_utils::debug_to_slice, hash_utils::RecordingHasher};

    use crate::bitboard::Bitboard;

    #[test]
    fn from_bits_and_bits_roundtrip_empty() {
        let bb = Bitboard::from_bits(0);
        assert_eq!(bb.bits(), Bitboard::EMPTY.bits());
    }

    #[test]
    fn from_bits_and_bits_roundtrip_all() {
        let bb = Bitboard::from_bits(u64::MAX);
        assert_eq!(bb.bits(), Bitboard::ALL.bits());
    }

    #[test]
    fn from_bits_and_bits_preserve_arbitrary_mask() {
        let mask = 0x00F_0000_0000_FF00;
        let bb = Bitboard::from_bits(mask);
        assert_eq!(bb.bits(), mask);
    }

    #[test]
    fn is_empty_true_for_empty() {
        assert!(Bitboard::EMPTY.is_empty());
    }

    #[test]
    fn is_empty_false_for_non_empty() {
        assert!(!Bitboard::from_bits(1).is_empty());
    }

    #[test]
    fn is_not_empty_false_for_empty() {
        assert!(!Bitboard::EMPTY.is_not_empty());
    }

    #[test]
    fn is_not_empty_true_for_non_empty() {
        assert!(Bitboard::from_bits(1).is_not_empty());
    }

    #[test]
    fn union_combines_disjoint_masks() {
        let a = Bitboard::from_bits(0b0011);
        let b = Bitboard::from_bits(0b1100);
        assert_eq!(a.union(b).bits(), 0b1111);
    }

    #[test]
    fn union_is_idempotent_for_overlapping_bits() {
        let a = Bitboard::from_bits(0b0110);
        let b = Bitboard::from_bits(0b0011);
        assert_eq!(a.union(b).bits(), 0b0111);
    }

    #[test]
    fn intersect_keeps_common_bits() {
        let a = Bitboard::from_bits(0b0110);
        let b = Bitboard::from_bits(0b0011);
        assert_eq!(a.intersect(b).bits(), 0b0010);
    }

    #[test]
    fn intersect_returns_empty_for_disjoint_masks() {
        let a = Bitboard::from_bits(0b0011);
        let b = Bitboard::from_bits(0b1100);
        assert_eq!(a.intersect(b), Bitboard::EMPTY);
    }

    #[test]
    fn difference_removes_overlapping_bits() {
        let a = Bitboard::from_bits(0b0110);
        let b = Bitboard::from_bits(0b0011);
        assert_eq!(a.difference(b).bits(), 0b0100);
    }

    #[test]
    fn difference_is_noop_for_disjoint_masks() {
        let a = Bitboard::from_bits(0b0011);
        let b = Bitboard::from_bits(0b1100);
        assert_eq!(a.difference(b), a);
    }

    #[test]
    fn xor_toggles_differing_bits() {
        let a = Bitboard::from_bits(0b0110);
        let b = Bitboard::from_bits(0b0011);
        assert_eq!(a.xor(b).bits(), 0b0101);
    }

    #[test]
    fn xor_clears_identical_bits() {
        let a = Bitboard::from_bits(0b0110);
        assert_eq!(a.xor(a), Bitboard::EMPTY);
    }

    #[test]
    fn complement_inverts_empty_to_all() {
        assert_eq!(Bitboard::EMPTY.complement(), Bitboard::ALL);
    }

    #[test]
    fn complement_inverts_all_to_empty() {
        assert_eq!(Bitboard::ALL.complement(), Bitboard::EMPTY);
    }

    #[test]
    fn from_index_accepts_lower_bound() {
        assert_eq!(Bitboard::from_index(0), Some(Bitboard::from_bits(1)));
    }

    #[test]
    fn from_index_accepts_upper_bound() {
        assert_eq!(
            Bitboard::from_index(63),
            Some(Bitboard::from_bits(1_u64 << 63))
        );
    }

    #[test]
    fn from_index_rejects_out_of_bounds() {
        assert_eq!(Bitboard::from_index(64), None);
    }

    #[test]
    fn contains_index_true_for_set_bit() {
        let bb = Bitboard::from_bits(1_u64 << 12);
        assert!(bb.contains_index(12));
    }

    #[test]
    fn contains_index_false_for_unset_bit() {
        let bb = Bitboard::from_bits(1_u64 << 12);
        assert!(!bb.contains_index(13));
    }

    #[test]
    fn contains_index_false_for_out_of_bounds() {
        assert!(!Bitboard::ALL.contains_index(64));
    }

    #[test]
    fn with_index_sets_bit() {
        let bb = Bitboard::EMPTY.with_index(63);
        assert_eq!(bb.bits(), 1_u64 << 63);
    }

    #[test]
    fn with_index_is_noop_for_out_of_bounds() {
        let bb = Bitboard::from_bits(7);
        assert_eq!(bb.with_index(64), bb);
    }

    #[test]
    fn without_index_clears_bit() {
        let bb = Bitboard::from_bits(0b1010).without_index(1);
        assert_eq!(bb.bits(), 0b1000);
    }

    #[test]
    fn without_index_is_noop_for_out_of_bounds() {
        let bb = Bitboard::from_bits(7);
        assert_eq!(bb.without_index(u8::MAX), bb);
    }

    #[test]
    fn count_zero_for_empty() {
        assert_eq!(Bitboard::EMPTY.count(), 0);
    }

    #[test]
    fn count_matches_set_bits() {
        assert_eq!(Bitboard::from_bits(0b1011_0010).count(), 4);
    }

    #[test]
    fn lsb_index_none_for_empty() {
        assert_eq!(Bitboard::EMPTY.lsb_index(), None);
    }

    #[test]
    fn lsb_index_returns_lowest_set_bit() {
        assert_eq!(Bitboard::from_bits(0b1010_0000).lsb_index(), Some(5));
    }

    #[test]
    fn lsb_index_accepts_upper_bound() {
        assert_eq!(Bitboard::from_bits(1_u64 << 63).lsb_index(), Some(63));
    }

    #[test]
    fn msb_index_none_for_empty() {
        assert_eq!(Bitboard::EMPTY.msb_index(), None);
    }

    #[test]
    fn msb_index_returns_lower_bound() {
        assert_eq!(Bitboard::from_bits(1).msb_index(), Some(0));
    }

    #[test]
    fn msb_index_returns_highest_set_bit() {
        assert_eq!(Bitboard::from_bits(0b1010_0000).msb_index(), Some(7));
    }

    #[test]
    fn msb_index_accepts_upper_bound() {
        assert_eq!(Bitboard::from_bits(1_u64 << 63).msb_index(), Some(63));
    }

    #[test]
    fn without_lsb_empty_stays_empty() {
        assert_eq!(Bitboard::EMPTY.without_lsb(), Bitboard::EMPTY);
    }

    #[test]
    fn without_lsb_clears_lowest_set_bit() {
        assert_eq!(
            Bitboard::from_bits(0b1010_0100).without_lsb().bits(),
            0b1010_0000
        );
    }

    #[test]
    fn iter_starts_with_empty_bitboard() {
        let mut iter = Bitboard::EMPTY.iter();
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn eq_is_reflexive() {
        assert_eq!(Bitboard::ALL, Bitboard::ALL);
    }

    #[test]
    fn ne_distinguishes_different_bitboards() {
        assert_ne!(Bitboard::EMPTY, Bitboard::ALL);
    }

    #[test]
    fn copy_preserves_bitboard() {
        let original = Bitboard::from_bits(0x0123_4567_89AB_CDEF);
        let copied = original;
        assert_eq!(copied, original);
    }

    #[test]
    fn clone_preserves_bitboard() {
        let original = Bitboard::from_bits(0x0123_4567_89AB_CDEF);
        #[allow(clippy::clone_on_copy)]
        let cloned = original.clone();
        assert_eq!(cloned, original);
    }

    #[test]
    fn hash_differs_for_different_bitboards() {
        let mut h1 = RecordingHasher(0);
        Bitboard::EMPTY.hash(&mut h1);

        let mut h2 = RecordingHasher(0);
        Bitboard::ALL.hash(&mut h2);

        assert_ne!(h1.finish(), h2.finish());
    }

    #[test]
    fn debug_formats_without_panic() {
        let mut buf = [0u8; 64];
        assert_ne!(debug_to_slice(Bitboard::ALL, &mut buf), "");
    }
}
