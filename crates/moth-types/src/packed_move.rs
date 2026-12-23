#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Move(u16);

impl Move {
    pub const fn from_raw(raw: u16) -> Self {
        Self(raw)
    }

    pub const fn raw(self) -> u16 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use core::hash::{Hash, Hasher};
    use moth_test_utils::{fmt_utils::debug_to_slice, hash_utils::RecordingHasher};

    use crate::packed_move::Move;

    #[test]
    fn from_raw_and_raw_roundtrip_zero() {
        let mv = Move::from_raw(0);
        assert_eq!(mv.raw(), 0);
    }

    #[test]
    fn from_raw_and_raw_roundtrip_max() {
        let mv = Move::from_raw(u16::MAX);
        assert_eq!(mv.raw(), u16::MAX);
    }

    #[test]
    fn from_raw_and_raw_preserve_arbitrary_bits() {
        let mv = Move::from_raw(0b1010_1100_0101_0011);
        assert_eq!(mv.raw(), 0b1010_1100_0101_0011);
    }

    #[test]
    fn eq_is_reflexive() {
        let mv = Move::from_raw(0x1234);
        assert_eq!(mv, mv);
    }

    #[test]
    fn ne_distinguishes_different_moves() {
        assert_ne!(Move::from_raw(1), Move::from_raw(2));
    }

    #[test]
    fn copy_preserves_move() {
        let original = Move::from_raw(0x0F0F);
        let copied = original;
        assert_eq!(copied, original);
    }

    #[test]
    fn clone_preserves_move() {
        let original = Move::from_raw(0x00FF);
        #[allow(clippy::clone_on_copy)]
        let cloned = original.clone();
        assert_eq!(cloned, original);
    }

    #[test]
    fn hash_differs_for_different_moves() {
        let mut h1 = RecordingHasher(0);
        Move::from_raw(0x0001).hash(&mut h1);

        let mut h2 = RecordingHasher(0);
        Move::from_raw(0x0002).hash(&mut h2);

        assert_ne!(h1.finish(), h2.finish());
    }

    #[test]
    fn debug_formats_move() {
        let mut buf = [0u8; 64];
        let formatted = debug_to_slice(Move::from_raw(0x1234), &mut buf);
        assert_ne!(formatted, "");
    }
}
