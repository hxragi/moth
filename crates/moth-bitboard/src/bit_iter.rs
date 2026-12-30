use crate::bitboard::Bitboard;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BitIter(Bitboard);

impl BitIter {
    pub const fn new(bb: Bitboard) -> Self {
        Self(bb)
    }
}

impl Iterator for BitIter {
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        let non_empty = self.0.non_empty()?;
        self.0 = non_empty.without_lsb();
        Some(non_empty.lsb_index())
    }
}

#[cfg(test)]
mod tests {
    use core::hash::{Hash, Hasher};

    use moth_test_utils::{fmt_utils::debug_to_slice, hash_utils::RecordingHasher};

    use crate::{bit_iter::BitIter, bitboard::Bitboard};

    #[test]
    fn new_creates_iter_over_bitboard() {
        let mut iter = BitIter::new(Bitboard::from_bits(1 << 3));
        assert_eq!(iter.next(), Some(3));
    }

    #[test]
    fn next_returns_none_for_empty() {
        let mut iter = BitIter::new(Bitboard::EMPTY);
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn next_yields_indices_in_ascending_order() {
        let mut iter = BitIter::new(Bitboard::from_bits((1 << 0) | (1 << 7) | (1 << 63)));
        assert_eq!(iter.next(), Some(0));
        assert_eq!(iter.next(), Some(7));
        assert_eq!(iter.next(), Some(63));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn copy_preserves_bit_iter() {
        let original = BitIter::new(Bitboard::from_bits(1 << 5));
        let mut copied = original;
        assert_eq!(copied.next(), Some(5));
    }

    #[test]
    fn clone_preserves_bit_iter() {
        let original = BitIter::new(Bitboard::from_bits(1 << 9));
        #[allow(clippy::clone_on_copy)]
        let mut cloned = original.clone();
        assert_eq!(cloned.next(), Some(9));
    }

    #[test]
    fn eq_is_reflexive() {
        let iter = BitIter::new(Bitboard::ALL);
        assert_eq!(iter, iter);
    }

    #[test]
    fn ne_distinguishes_different_iters() {
        let a = BitIter::new(Bitboard::EMPTY);
        let b = BitIter::new(Bitboard::ALL);
        assert_ne!(a, b);
    }

    #[test]
    fn hash_differs_for_different_iters() {
        let mut h1 = RecordingHasher(0);
        BitIter::new(Bitboard::EMPTY).hash(&mut h1);

        let mut h2 = RecordingHasher(0);
        BitIter::new(Bitboard::ALL).hash(&mut h2);

        assert_ne!(h1.finish(), h2.finish());
    }

    #[test]
    fn debug_formats_without_panic() {
        let mut buf = [0u8; 64];
        let iter = BitIter::new(Bitboard::from_bits(1));
        assert_ne!(debug_to_slice(iter, &mut buf), "");
    }
}
