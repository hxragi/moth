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
