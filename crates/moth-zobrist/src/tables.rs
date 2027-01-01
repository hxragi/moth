use moth_types::{castling::CastlingRights, piece::Piece, square::Square};

use crate::prng::SplitMix64;

const PIECE_TYPE_COUNT: usize = 6;
const PIECE_COUNT: usize = 12;
const SQUARE_COUNT: usize = 64;
const CASTLING_STATES: usize = 16;
const FILE_COUNT: usize = 8;

const ZOBRIST_SEED: u64 = u64::from_be_bytes(*b"MOTHZOBR");

struct Table {
    piece_square: [[u64; SQUARE_COUNT]; PIECE_COUNT],
    side_to_move: u64,
    castling: [u64; CASTLING_STATES],
    en_passant: [u64; FILE_COUNT],
}

const fn generate_table(seed: u64) -> Table {
    let mut prng = SplitMix64::new(seed);

    let mut piece_square = [[0u64; SQUARE_COUNT]; PIECE_COUNT];
    let mut piece = 0;
    while piece < PIECE_COUNT {
        let mut square = 0;
        while square < SQUARE_COUNT {
            piece_square[piece][square] = prng.next_value_non_zero();
            square += 1;
        }
        piece += 1;
    }

    let side_to_move = prng.next_value_non_zero();

    let mut castling = [0u64; CASTLING_STATES];
    let mut mask = 1;
    while mask < CASTLING_STATES {
        castling[mask] = prng.next_value_non_zero();
        mask += 1;
    }

    let mut en_passant = [0u64; FILE_COUNT];
    let mut file = 0;
    while file < FILE_COUNT {
        en_passant[file] = prng.next_value_non_zero();
        file += 1;
    }

    Table {
        piece_square,
        side_to_move,
        castling,
        en_passant,
    }
}

const TABLE: Table = generate_table(ZOBRIST_SEED);

const PIECE_SQUARE: [[u64; SQUARE_COUNT]; PIECE_COUNT] = TABLE.piece_square;
const SIDE_TO_MOVE: u64 = TABLE.side_to_move;
const CASTLING: [u64; CASTLING_STATES] = TABLE.castling;
const EN_PASSANT: [u64; FILE_COUNT] = TABLE.en_passant;

#[inline]
pub const fn piece_index(piece: Piece) -> usize {
    (piece.color() as usize) * PIECE_TYPE_COUNT + (piece.piece_type() as usize)
}

#[inline]
pub const fn piece_key(piece: Piece, square: Square) -> u64 {
    PIECE_SQUARE[piece_index(piece)][square.index() as usize]
}

#[inline]
pub const fn side_key() -> u64 {
    SIDE_TO_MOVE
}

#[inline]
pub const fn castling_key(rights: CastlingRights) -> u64 {
    CASTLING[rights.bits() as usize]
}

#[inline]
pub const fn en_passant_key(square: Square) -> u64 {
    EN_PASSANT[(square.index() % 8) as usize]
}

#[cfg(test)]
mod tests {
    use crate::tables::{
        CASTLING, EN_PASSANT, PIECE_SQUARE, SIDE_TO_MOVE, ZOBRIST_SEED, generate_table,
    };

    #[test]
    fn const_generate_table() {
        let table = generate_table(ZOBRIST_SEED);
        assert_eq!(table.piece_square, PIECE_SQUARE);
        assert_eq!(table.side_to_move, SIDE_TO_MOVE);
        assert_eq!(table.en_passant, EN_PASSANT);
        assert_eq!(table.castling, CASTLING);
    }

    #[test]
    fn not_zero_generate_table() {
        let table = generate_table(ZOBRIST_SEED);
        for piece in table.piece_square {
            for square in piece {
                assert_ne!(square, 0);
            }
        }
        assert_ne!(table.side_to_move, 0);
        assert_eq!(table.castling[0], 0);
        for &mask in &table.castling[1..] {
            assert_ne!(mask, 0);
        }
        for file in table.en_passant {
            assert_ne!(file, 0);
        }
    }

    #[test]
    fn equal_seed_generate_table() {
        let first = generate_table(ZOBRIST_SEED);
        let second = generate_table(ZOBRIST_SEED);
        assert_eq!(first.piece_square, second.piece_square);
        assert_eq!(first.side_to_move, second.side_to_move);
        assert_eq!(first.castling, second.castling);
        assert_eq!(first.en_passant, second.en_passant);
    }
}
