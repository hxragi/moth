#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    White,
    Black,
}

#[cfg(test)]
mod tests {
    use core::hash::{Hash, Hasher};
    use moth_test_utils::{fmt_utils::debug_to_slice, hash_utils::RecordingHasher};

    use crate::color::Color;

    #[test]
    fn eq_white_is_reflexive() {
        assert_eq!(Color::White, Color::White);
    }

    #[test]
    fn eq_black_is_reflexive() {
        assert_eq!(Color::Black, Color::Black);
    }

    #[test]
    fn ne_distinguishes_white_and_black() {
        assert_ne!(Color::White, Color::Black);
    }

    #[test]
    fn copy_preserves_color() {
        let original = Color::White;
        let copied = original;
        assert_eq!(copied, Color::White);
    }

    #[test]
    fn clone_preserves_color() {
        let original = Color::Black;
        #[allow(clippy::clone_on_copy)]
        let cloned = original.clone();
        assert_eq!(cloned, Color::Black);
    }

    #[test]
    fn hash_differs_between_variants() {
        let mut white_hasher = RecordingHasher(0);
        Color::White.hash(&mut white_hasher);

        let mut black_hasher = RecordingHasher(0);
        Color::Black.hash(&mut black_hasher);

        assert_ne!(white_hasher.finish(), black_hasher.finish());
    }

    #[test]
    fn debug_formats_white() {
        let mut buf = [0u8; 32];
        assert_eq!(debug_to_slice(Color::White, &mut buf), "White");
    }

    #[test]
    fn debug_formats_black() {
        let mut buf = [0u8; 32];
        assert_eq!(debug_to_slice(Color::Black, &mut buf), "Black");
    }

    #[test]
    fn repr_discriminants_match_u8() {
        assert_eq!(Color::White as u8, 0);
        assert_eq!(Color::Black as u8, 1);
    }
}
