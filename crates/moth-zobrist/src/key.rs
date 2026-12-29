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
    use moth_types::{
        castling::CastlingRights, color::Color, piece::Piece, piece_type::PieceType, square::Square,
    };

    use crate::{
        key::ZobristKey,
        tables::{castling_key, en_passant_key, piece_key, side_key},
    };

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

    fn square(index: u8) -> Square {
        #[allow(clippy::unwrap_used)]
        Square::new(index).unwrap()
    }

    #[test]
    fn toggle_piece_from_empty_matches_piece_key() {
        let piece = Piece::new(Color::Black, PieceType::King);
        let square = square(42);
        assert_eq!(
            ZobristKey::EMPTY.toggle_piece(piece, square).raw(),
            piece_key(piece, square)
        );
    }

    #[test]
    fn toggle_piece_is_self_inverse() {
        let base = ZobristKey::from_raw(u64::from_be_bytes(*b"ZOBRTEST"));
        let piece = Piece::new(Color::Black, PieceType::King);
        let square = square(42);
        assert_eq!(
            base.toggle_piece(piece, square).toggle_piece(piece, square),
            base
        );
    }

    #[test]
    fn toggle_piece_distinguishes_piece_and_square() {
        let white_king = Piece::new(Color::White, PieceType::King);
        let black_king = Piece::new(Color::Black, PieceType::King);
        let black_knight = Piece::new(Color::Black, PieceType::Knight);
        let square42 = square(42);
        let square52 = square(52);

        assert_eq!(
            ZobristKey::EMPTY.toggle_piece(white_king, square42),
            ZobristKey::EMPTY.toggle_piece(white_king, square42)
        );
        assert_ne!(
            ZobristKey::EMPTY.toggle_piece(white_king, square42),
            ZobristKey::EMPTY.toggle_piece(white_king, square52)
        );
        assert_ne!(
            ZobristKey::EMPTY.toggle_piece(white_king, square42),
            ZobristKey::EMPTY.toggle_piece(black_king, square42)
        );
        assert_ne!(
            ZobristKey::EMPTY.toggle_piece(black_king, square42),
            ZobristKey::EMPTY.toggle_piece(black_knight, square42)
        );
        assert_ne!(
            ZobristKey::EMPTY.toggle_piece(white_king, square42),
            ZobristKey::EMPTY.toggle_piece(black_knight, square42)
        );
    }

    #[test]
    fn toggle_side_from_empty_matches_side_key() {
        assert_eq!(ZobristKey::EMPTY.toggle_side().raw(), side_key());
    }

    #[test]
    fn toggle_side_is_self_inverse() {
        let base = ZobristKey::from_raw(u64::from_be_bytes(*b"ZOBRTEST"));
        assert_eq!(base.toggle_side().toggle_side(), base);
    }

    #[test]
    fn toggle_castling_empty_is_noop() {
        let base = ZobristKey::from_raw(u64::from_be_bytes(*b"ZOBRTEST"));
        assert_eq!(base.toggle_castling(CastlingRights::EMPTY), base);
    }

    #[test]
    fn toggle_castling_is_self_inverse() {
        let base = ZobristKey::from_raw(u64::from_be_bytes(*b"ZOBRTEST"));
        assert_eq!(
            base.toggle_castling(CastlingRights::ALL)
                .toggle_castling(CastlingRights::ALL),
            base
        );
    }

    #[test]
    fn toggle_castling_from_empty_matches_castling_key() {
        let piece_type = CastlingRights::ALL;
        assert_eq!(
            ZobristKey::EMPTY.toggle_castling(piece_type).raw(),
            castling_key(piece_type)
        );
    }

    #[test]
    fn toggle_castling_distinguishes_different_rights() {
        assert_ne!(
            ZobristKey::EMPTY.toggle_castling(CastlingRights::WHITE_KING),
            ZobristKey::EMPTY.toggle_castling(CastlingRights::WHITE_QUEEN)
        );
    }

    #[test]
    fn toggle_en_passant_from_empty_matches_en_passant_key() {
        let square = square(42);
        assert_eq!(
            ZobristKey::EMPTY.toggle_en_passant(square).raw(),
            en_passant_key(square)
        );
    }

    #[test]
    fn toggle_en_passant_is_self_inverse() {
        let base = ZobristKey::from_raw(u64::from_be_bytes(*b"ZOBRTEST"));
        let square = square(42);
        assert_eq!(
            base.toggle_en_passant(square).toggle_en_passant(square),
            base
        );
    }

    #[test]
    fn toggle_en_passant_same_file_cancels_out() {
        let base = ZobristKey::from_raw(0x89AB_CDEF);
        assert_eq!(
            base.toggle_en_passant(square(42))
                .toggle_en_passant(square(50)),
            base
        );
    }

    #[test]
    fn toggle_en_passant_distinguishes_different_files() {
        assert_ne!(
            ZobristKey::EMPTY.toggle_en_passant(square(42)),
            ZobristKey::EMPTY.toggle_en_passant(square(52))
        );
    }

    #[test]
    fn toggles_are_order_independent() {
        let white_king = Piece::new(Color::White, PieceType::King);
        let black_knight = Piece::new(Color::Black, PieceType::Knight);

        let forward = ZobristKey::EMPTY
            .toggle_piece(white_king, square(42))
            .toggle_piece(black_knight, square(52))
            .toggle_castling(CastlingRights::ALL)
            .toggle_en_passant(square(1))
            .toggle_side();

        let reverse = ZobristKey::EMPTY
            .toggle_side()
            .toggle_en_passant(square(1))
            .toggle_castling(CastlingRights::ALL)
            .toggle_piece(black_knight, square(52))
            .toggle_piece(white_king, square(42));

        assert_eq!(forward, reverse);
    }
}
