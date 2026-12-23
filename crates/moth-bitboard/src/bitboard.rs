#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Bitboard(u64);

impl Bitboard {
    pub const EMPTY: Self = Self(0);
    pub const ALL: Self = Self(u64::MAX);

    pub const fn from_bits(bits: u64) -> Self {
        Self(bits)
    }

    pub const fn bits(self) -> u64 {
        self.0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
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
        let bb = Bitboard::from_bits(1);
        assert!(!bb.is_empty());
    }

    #[test]
    fn is_empty_false_for_all() {
        assert!(!Bitboard::ALL.is_empty());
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
