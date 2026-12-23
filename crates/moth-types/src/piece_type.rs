#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PieceType {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

#[cfg(test)]
mod tests {
    use core::{
        fmt::Write,
        hash::{Hash, Hasher},
    };

    use crate::piece_type::PieceType;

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

    fn debug_to_slice<'a>(value: PieceType, buf: &'a mut [u8]) -> &'a str {
        let mut writer = SliceWriter { buf, pos: 0 };
        let _ = write!(writer, "{value:?}");
        let len = writer.pos;
        core::str::from_utf8(&writer.buf[..len]).unwrap_or("")
    }

    fn hash_piece(piece: PieceType) -> u64 {
        let mut hasher = RecordingHasher(0);
        piece.hash(&mut hasher);
        hasher.finish()
    }

    #[test]
    fn eq_pawn_is_reflexive() {
        assert_eq!(PieceType::Pawn, PieceType::Pawn);
    }

    #[test]
    fn eq_knight_is_reflexive() {
        assert_eq!(PieceType::Knight, PieceType::Knight);
    }

    #[test]
    fn eq_bishop_is_reflexive() {
        assert_eq!(PieceType::Bishop, PieceType::Bishop);
    }

    #[test]
    fn eq_rook_is_reflexive() {
        assert_eq!(PieceType::Rook, PieceType::Rook);
    }

    #[test]
    fn eq_queen_is_reflexive() {
        assert_eq!(PieceType::Queen, PieceType::Queen);
    }

    #[test]
    fn eq_king_is_reflexive() {
        assert_eq!(PieceType::King, PieceType::King);
    }

    #[test]
    fn ne_distinguishes_pawn_and_king() {
        assert_ne!(PieceType::Pawn, PieceType::King);
    }

    #[test]
    fn copy_preserves_piece_type() {
        let original = PieceType::Queen;
        let copied = original;
        assert_eq!(copied, PieceType::Queen);
    }

    #[test]
    fn clone_preserves_piece_type() {
        let original = PieceType::Rook;
        let cloned = original.clone();
        assert_eq!(cloned, PieceType::Rook);
    }

    #[test]
    fn hash_differs_across_all_variants() {
        let hashes = [
            hash_piece(PieceType::Pawn),
            hash_piece(PieceType::Knight),
            hash_piece(PieceType::Bishop),
            hash_piece(PieceType::Rook),
            hash_piece(PieceType::Queen),
            hash_piece(PieceType::King),
        ];

        for (i, left) in hashes.iter().enumerate() {
            for right in &hashes[i + 1..] {
                assert_ne!(left, right);
            }
        }
    }

    #[test]
    fn debug_formats_pawn() {
        let mut buf = [0u8; 32];
        assert_eq!(debug_to_slice(PieceType::Pawn, &mut buf), "Pawn");
    }

    #[test]
    fn debug_formats_knight() {
        let mut buf = [0u8; 32];
        assert_eq!(debug_to_slice(PieceType::Knight, &mut buf), "Knight");
    }

    #[test]
    fn debug_formats_bishop() {
        let mut buf = [0u8; 32];
        assert_eq!(debug_to_slice(PieceType::Bishop, &mut buf), "Bishop");
    }

    #[test]
    fn debug_formats_rook() {
        let mut buf = [0u8; 32];
        assert_eq!(debug_to_slice(PieceType::Rook, &mut buf), "Rook");
    }

    #[test]
    fn debug_formats_queen() {
        let mut buf = [0u8; 32];
        assert_eq!(debug_to_slice(PieceType::Queen, &mut buf), "Queen");
    }

    #[test]
    fn debug_formats_king() {
        let mut buf = [0u8; 32];
        assert_eq!(debug_to_slice(PieceType::King, &mut buf), "King");
    }

    #[test]
    fn repr_size_is_one_byte() {
        assert_eq!(size_of::<PieceType>(), 1);
    }

    #[test]
    fn repr_align_is_one_byte() {
        assert_eq!(align_of::<PieceType>(), 1);
    }

    #[test]
    fn discriminant_pawn_is_zero() {
        assert_eq!(PieceType::Pawn as u8, 0);
    }

    #[test]
    fn discriminant_knight_is_one() {
        assert_eq!(PieceType::Knight as u8, 1);
    }

    #[test]
    fn discriminant_bishop_is_two() {
        assert_eq!(PieceType::Bishop as u8, 2);
    }

    #[test]
    fn discriminant_rook_is_three() {
        assert_eq!(PieceType::Rook as u8, 3);
    }

    #[test]
    fn discriminant_queen_is_four() {
        assert_eq!(PieceType::Queen as u8, 4);
    }

    #[test]
    fn discriminant_king_is_five() {
        assert_eq!(PieceType::King as u8, 5);
    }
}
