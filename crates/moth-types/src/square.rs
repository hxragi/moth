#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Square(u8);

impl Square {
    pub const fn new(index: u8) -> Option<Self> {
        match index {
            0..=63 => Some(Square(index)),
            _ => None,
        }
    }

    pub const fn index(self) -> u8 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use core::hash::{Hash, Hasher};
    use moth_test_utils::{fmt_utils::debug_to_slice, hash_utils::RecordingHasher};

    use crate::square::Square;

    #[test]
    fn new_accepts_lower_bound() {
        assert!(Square::new(0).is_some());
    }

    #[test]
    fn new_accepts_upper_bound() {
        assert!(Square::new(63).is_some());
    }

    #[test]
    fn new_rejects_first_out_of_bound_index() {
        assert_eq!(Square::new(64), None);
    }

    #[test]
    fn new_rejects_max_u8_index() {
        assert_eq!(Square::new(u8::MAX), None);
    }

    #[test]
    fn index_returns_stored_value() {
        let Some(square) = Square::new(42) else {
            panic!("expected valid square");
        };
        assert_eq!(square.index(), 42);
    }

    #[test]
    fn copy_preserves_square() {
        let Some(original) = Square::new(12) else {
            panic!("expected valid square");
        };
        let copied = original;
        assert_eq!(copied, original);
    }

    #[test]
    fn clone_preserves_square() {
        let Some(original) = Square::new(12) else {
            panic!("expected valid square");
        };
        #[allow(clippy::clone_on_copy)]
        let cloned = original.clone();
        assert_eq!(cloned, original);
    }

    #[test]
    fn hash_writes_index_bytes() {
        let Some(square) = Square::new(7) else {
            panic!("expected valid square");
        };
        let mut hasher = RecordingHasher(0);
        square.hash(&mut hasher);
        assert_eq!(hasher.finish(), 7);
    }

    #[test]
    fn debug_formats_square() {
        let Some(square) = Square::new(0) else {
            panic!("expected valid square");
        };
        let mut buf = [0u8; 32];
        let formatted = debug_to_slice(square, &mut buf);
        assert_ne!(formatted, "");
    }
}
