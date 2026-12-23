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
    use core::{
        fmt::Write,
        hash::{Hash, Hasher},
    };

    use crate::square::Square;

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

    fn debug_to_slice<'a>(value: Square, buf: &'a mut [u8]) -> &'a str {
        let mut writer = SliceWriter { buf, pos: 0 };
        let _ = write!(writer, "{value:?}");
        let len = writer.pos;
        core::str::from_utf8(&writer.buf[..len]).unwrap_or("")
    }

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
        let square = Square::new(42).unwrap();
        assert_eq!(square.index(), 42);
    }

    #[test]
    fn copy_preserves_square() {
        let original = Square::new(12).unwrap();
        let copied = original;
        assert_eq!(copied, original);
    }

    #[test]
    fn clone_preserves_square() {
        let original = Square::new(12).unwrap();
        #[allow(clippy::clone_on_copy)]
        let cloned = original.clone();
        assert_eq!(cloned, original);
    }

    #[test]
    fn hash_writes_index_bytes() {
        let square = Square::new(7).unwrap();
        let mut hasher = RecordingHasher(0);
        square.hash(&mut hasher);
        assert_eq!(hasher.finish(), 7);
    }

    #[test]
    fn debug_formats_square() {
        let square = Square::new(0).unwrap();
        let mut buf = [0u8; 32];
        let formatted = debug_to_slice(square, &mut buf);
        assert!(!formatted.is_empty());
    }
}
