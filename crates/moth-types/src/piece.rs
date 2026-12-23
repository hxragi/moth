use crate::{color::Color, piece_type::PieceType};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Piece {
    color: Color,
    piece_type: PieceType,
}

impl Piece {
    pub const fn new(color: Color, piece_type: PieceType) -> Self {
        Self { color, piece_type }
    }

    pub const fn color(self) -> Color {
        self.color
    }

    pub const fn piece_type(self) -> PieceType {
        self.piece_type
    }
}

#[cfg(test)]
mod tests {
    use core::{
        fmt::{self, Write},
        hash::{Hash, Hasher},
    };

    use crate::{color::Color, piece::Piece, piece_type::PieceType};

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
        fn write_str(&mut self, s: &str) -> fmt::Result {
            let bytes = s.as_bytes();
            let available = self.buf.len().saturating_sub(self.pos);
            let to_copy = bytes.len().min(available);
            self.buf[self.pos..self.pos + to_copy].copy_from_slice(&bytes[..to_copy]);
            self.pos += to_copy;
            Ok(())
        }
    }

    fn format_debug(piece: Piece, buf: &mut [u8]) -> &str {
        let mut writer = SliceWriter { buf, pos: 0 };
        let _ = write!(writer, "{piece:?}");
        let len = writer.pos;
        core::str::from_utf8(&writer.buf[..len]).unwrap_or("")
    }

    #[test]
    fn new_stores_color_and_piece_type() {
        let piece = Piece::new(Color::White, PieceType::Queen);
        assert_eq!(piece.color(), Color::White);
        assert_eq!(piece.piece_type(), PieceType::Queen);
    }

    #[test]
    fn getters_return_stored_values_for_black_piece() {
        let piece = Piece::new(Color::Black, PieceType::Knight);
        assert_eq!(piece.color(), Color::Black);
        assert_eq!(piece.piece_type(), PieceType::Knight);
    }

    #[test]
    fn eq_is_reflexive() {
        let piece = Piece::new(Color::White, PieceType::Rook);
        assert_eq!(piece, piece);
    }

    #[test]
    fn ne_distinguishes_different_colors() {
        let white_king = Piece::new(Color::White, PieceType::King);
        let black_king = Piece::new(Color::Black, PieceType::King);
        assert_ne!(white_king, black_king);
    }

    #[test]
    fn ne_distinguishes_different_piece_types() {
        let white_bishop = Piece::new(Color::White, PieceType::Bishop);
        let white_queen = Piece::new(Color::White, PieceType::Queen);
        assert_ne!(white_bishop, white_queen);
    }

    #[test]
    fn copy_preserves_piece() {
        let original = Piece::new(Color::Black, PieceType::Rook);
        let copied = original;
        assert_eq!(copied, original);
    }

    #[test]
    fn clone_preserves_piece() {
        let original = Piece::new(Color::White, PieceType::Pawn);
        #[allow(clippy::clone_on_copy)]
        let cloned = original.clone();
        assert_eq!(cloned, original);
    }

    #[test]
    fn hash_differs_for_different_pieces() {
        let mut h1 = RecordingHasher(0);
        Piece::new(Color::White, PieceType::Pawn).hash(&mut h1);

        let mut h2 = RecordingHasher(0);
        Piece::new(Color::Black, PieceType::Pawn).hash(&mut h2);

        assert_ne!(h1.finish(), h2.finish());
    }

    #[test]
    fn debug_formats_piece() {
        let piece = Piece::new(Color::White, PieceType::King);
        let mut buf = [0u8; 64];
        let formatted = format_debug(piece, &mut buf);
        assert!(formatted.contains("White"));
        assert!(formatted.contains("King"));
    }
}
