use moth_types::{castling::CastlingRights, piece::Piece, square::Square};

use crate::tables::{castling_key, en_passant_key, piece_key, side_key};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ZobristKey(u64);

impl ZobristKey {
    pub const EMPTY: Self = Self(0);

    pub const fn raw(self) -> u64 {
        self.0
    }

    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    #[must_use]
    pub const fn xor(self, other: Self) -> Self {
        Self(self.0 ^ other.0)
    }

    #[must_use]
    pub const fn toggle_piece(self, piece: Piece, square: Square) -> Self {
        Self(self.0 ^ piece_key(piece, square))
    }

    #[must_use]
    pub const fn toggle_side(self) -> Self {
        Self(self.0 ^ side_key())
    }

    #[must_use]
    pub const fn toggle_castling(self, rights: CastlingRights) -> Self {
        Self(self.0 ^ castling_key(rights))
    }

    #[must_use]
    pub const fn toggle_en_passant(self, square: Square) -> Self {
        Self(self.0 ^ en_passant_key(square))
    }
}

impl From<ZobristKey> for u64 {
    fn from(id: ZobristKey) -> Self {
        id.raw()
    }
}

impl From<u64> for ZobristKey {
    fn from(raw: u64) -> Self {
        Self::from_raw(raw)
    }
}

#[cfg(test)]
mod tests {
    use core::hash::{Hash, Hasher};
    use moth_test_utils::{fmt_utils::debug_to_slice, hash_utils::RecordingHasher};

    use crate::key::ZobristKey;

    #[test]
    fn none_raw_is_empty() {
        assert_eq!(ZobristKey::EMPTY.raw(), 0);
    }

    #[test]
    fn empty_is_empty() {
        assert!(ZobristKey::EMPTY.is_empty());
    }

    #[test]
    fn none_raw_not_is_empty() {
        assert!(!ZobristKey::from_raw(1).is_empty());
        assert!(!ZobristKey::from_raw(u64::MAX).is_empty());
    }

    #[test]
    fn from_raw_zero_is_empty() {
        assert_eq!(ZobristKey::from_raw(0), ZobristKey::EMPTY);
    }

    #[test]
    fn from_raw_valid_with_raw() {
        assert_eq!(ZobristKey::from_raw(0), ZobristKey(0));
        assert_eq!(ZobristKey::from_raw(1), ZobristKey(1));
        assert_eq!(ZobristKey::from_raw(u64::MAX), ZobristKey(u64::MAX));
    }

    #[test]
    fn value_xor_with_different_values_differs() {
        let a = ZobristKey::from_raw(169);
        let b = ZobristKey::from_raw(121);
        let c = ZobristKey::from_raw(225);
        assert_ne!(a.xor(b), a.xor(c));
    }

    #[test]
    fn value_xor_is_self_inverse() {
        let a = ZobristKey::from_raw(169);
        let b = ZobristKey::from_raw(121);
        assert_eq!(a.xor(b).xor(b), a);
    }

    #[test]
    fn value_xor_this_value_is_empty() {
        let a = ZobristKey::from_raw(169);
        assert_eq!(a.xor(a), ZobristKey::EMPTY);
    }

    #[test]
    fn value_xor_with_empty_is_this_value() {
        let a = ZobristKey::from_raw(169);
        assert_eq!(a.xor(ZobristKey::EMPTY), a);
    }

    #[test]
    fn from_u64_zero_is_empty() {
        assert_eq!(ZobristKey::from(0), ZobristKey::EMPTY);
    }

    #[test]
    fn from_u64_valid_value() {
        assert_eq!(ZobristKey::from(1).raw(), 1);
        assert_eq!(ZobristKey::from(u64::MAX).raw(), u64::MAX);
    }

    #[test]
    fn into_u64_returns_raw_value() {
        assert_eq!(u64::from(ZobristKey::EMPTY), 0);
        assert_eq!(u64::from(ZobristKey::from_raw(1)), 1);
        assert_eq!(u64::from(ZobristKey::from_raw(u64::MAX)), u64::MAX);
    }

    #[test]
    fn eq_is_reflexive() {
        assert_eq!(ZobristKey::from_raw(1), ZobristKey::from_raw(1));
    }

    #[test]
    fn ne_distinguishes_different_keys() {
        assert_ne!(ZobristKey::from_raw(1), ZobristKey::from_raw(2));
    }

    #[test]
    fn hash_differs_for_different_keys() {
        let mut h1 = RecordingHasher(0);
        ZobristKey::from_raw(1).hash(&mut h1);

        let mut h2 = RecordingHasher(0);
        ZobristKey::from_raw(2).hash(&mut h2);

        assert_ne!(h1.finish(), h2.finish());
    }

    #[test]
    fn debug_formats_key() {
        let mut buf = [0u8; 64];
        assert_ne!(debug_to_slice(ZobristKey::from_raw(1), &mut buf), "");
    }
}
