#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CastlingRights(u8);

impl CastlingRights {
    pub const EMPTY: Self = Self(0);
    pub const WHITE_KING: Self = Self(1 << 0);
    pub const WHITE_QUEEN: Self = Self(1 << 1);
    pub const BLACK_KING: Self = Self(1 << 2);
    pub const BLACK_QUEEN: Self = Self(1 << 3);
    pub const ALL: Self =
        Self(Self::WHITE_KING.0 | Self::WHITE_QUEEN.0 | Self::BLACK_KING.0 | Self::BLACK_QUEEN.0);

    pub const fn bits(self) -> u8 {
        self.0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    #[must_use]
    pub const fn with(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    #[must_use]
    pub const fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    pub const fn from_bits(bits: u8) -> Option<Self> {
        if (bits & !Self::ALL.0) == 0 {
            Some(Self(bits))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use core::{
        fmt::Write,
        hash::{Hash, Hasher},
    };

    use crate::castling::CastlingRights;

    struct RecordingHasher(u64);

    impl Hasher for RecordingHasher {
        fn finish(&self) -> u64 {
            self.0
        }

        fn write(&mut self, bytes: &[u8]) {
            self.0 = (self.0 << 8) | u64::from(bytes.first().copied().unwrap_or(0));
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

    fn debug_to_slice(value: CastlingRights, buf: &mut [u8]) -> &str {
        let mut writer = SliceWriter { buf, pos: 0 };
        let _ = write!(writer, "{value:?}");
        let len = writer.pos;
        core::str::from_utf8(&writer.buf[..len]).unwrap_or("")
    }

    #[test]
    fn bits_returns_raw_mask() {
        assert_eq!(CastlingRights::WHITE_KING.bits(), 0b0001);
    }

    #[test]
    fn is_empty_true_for_empty() {
        assert!(CastlingRights::EMPTY.is_empty());
    }

    #[test]
    fn is_empty_false_for_non_empty() {
        assert!(!CastlingRights::BLACK_QUEEN.is_empty());
    }

    #[test]
    fn contains_true_for_subset() {
        let rights = CastlingRights::WHITE_KING.with(CastlingRights::WHITE_QUEEN);
        assert!(rights.contains(CastlingRights::WHITE_KING));
    }

    #[test]
    fn contains_false_for_missing_flag() {
        assert!(!CastlingRights::WHITE_KING.contains(CastlingRights::BLACK_KING));
    }

    #[test]
    fn contains_true_for_empty_flag() {
        assert!(CastlingRights::WHITE_KING.contains(CastlingRights::EMPTY));
    }

    #[test]
    fn with_combines_distinct_flags() {
        let rights = CastlingRights::WHITE_KING.with(CastlingRights::BLACK_KING);
        assert_eq!(rights.bits(), 0b0101);
    }

    #[test]
    fn with_is_idempotent_for_existing_flag() {
        let rights = CastlingRights::WHITE_KING.with(CastlingRights::WHITE_KING);
        assert_eq!(rights, CastlingRights::WHITE_KING);
    }

    #[test]
    fn without_removes_present_flag() {
        let rights = CastlingRights::ALL.without(CastlingRights::WHITE_QUEEN);
        assert_eq!(rights.bits(), 0b1101);
    }

    #[test]
    fn without_is_noop_for_absent_flag() {
        let rights = CastlingRights::WHITE_KING.without(CastlingRights::BLACK_QUEEN);
        assert_eq!(rights, CastlingRights::WHITE_KING);
    }

    #[test]
    fn from_bits_accepts_zero() {
        assert_eq!(CastlingRights::from_bits(0), Some(CastlingRights::EMPTY));
    }

    #[test]
    fn from_bits_accepts_all_mask() {
        assert_eq!(CastlingRights::from_bits(0b1111), Some(CastlingRights::ALL));
    }

    #[test]
    fn from_bits_rejects_first_invalid_bit() {
        assert_eq!(CastlingRights::from_bits(0b0001_0000), None);
    }

    #[test]
    fn from_bits_rejects_u8_max() {
        assert_eq!(CastlingRights::from_bits(u8::MAX), None);
    }

    #[test]
    fn copy_preserves_castling_rights() {
        let original = CastlingRights::WHITE_KING;
        let copied = original;
        assert_eq!(copied, original);
    }

    #[test]
    fn clone_preserves_castling_rights() {
        let original = CastlingRights::BLACK_KING;
        let cloned = original.clone();
        assert_eq!(cloned, original);
    }

    #[test]
    fn eq_is_reflexive() {
        assert_eq!(CastlingRights::ALL, CastlingRights::ALL);
    }

    #[test]
    fn ne_distinguishes_different_masks() {
        assert_ne!(CastlingRights::WHITE_KING, CastlingRights::WHITE_QUEEN);
    }

    #[test]
    fn hash_differs_for_different_masks() {
        let mut h1 = RecordingHasher(0);
        CastlingRights::WHITE_KING.hash(&mut h1);

        let mut h2 = RecordingHasher(0);
        CastlingRights::BLACK_KING.hash(&mut h2);

        assert_ne!(h1.finish(), h2.finish());
    }

    #[test]
    fn debug_formats_without_panic() {
        let mut buf = [0u8; 64];
        assert_ne!(debug_to_slice(CastlingRights::ALL, &mut buf), "");
    }

    #[test]
    fn hash_differs_for_different_rights() {
        let mut h1 = RecordingHasher(0);
        CastlingRights::WHITE_KING.hash(&mut h1);

        let mut h2 = RecordingHasher(0);
        CastlingRights::BLACK_KING.hash(&mut h2);

        assert_ne!(h1.finish(), h2.finish());
    }

    #[test]
    fn debug_formats_castling_rights() {
        let mut buf = [0u8; 64];
        let formatted = debug_to_slice(CastlingRights::WHITE_KING, &mut buf);
        assert!(!formatted.is_empty());
    }
}
