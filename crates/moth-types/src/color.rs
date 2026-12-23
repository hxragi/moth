#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    White,
    Black,
}

#[cfg(test)]
mod tests {
    use core::{
        fmt::Write,
        hash::{Hash, Hasher},
    };

    use crate::color::Color;

    struct RecordingHasher(u64);

    impl Hasher for RecordingHasher {
        fn finish(&self) -> u64 {
            self.0
        }

        fn write(&mut self, bytes: &[u8]) {
            self.0 = (self.0 << 8) | (bytes.first().copied().unwrap_or(0) as u64);
        }
    }

    struct SliceWriter<'a> {
        buf: &'a mut [u8],
        pos: usize,
    }

    impl Write for SliceWriter<'_> {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            let bytes = s.as_bytes();
            let available = self.buf.len().saturating_sub(self.pos);
            let to_copy = bytes.len().min(available);
            self.buf[self.pos..self.pos + to_copy].copy_from_slice(&bytes[..to_copy]);
            self.pos += to_copy;
            Ok(())
        }
    }

    fn debug_to_slice<'a>(value: Color, buf: &'a mut [u8]) -> &'a str {
        let mut writer = SliceWriter { buf, pos: 0 };
        let _ = write!(writer, "{value:?}");
        let len = writer.pos;
        core::str::from_utf8(&writer.buf[..len]).unwrap_or("")
    }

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
    fn repr_discriminats_match_u8() {
        assert_eq!(Color::White as u8, 0);
        assert_eq!(Color::Black as u8, 1);
    }
}
