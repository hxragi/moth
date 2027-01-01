use moth_bitboard::bitboard::Bitboard;
use moth_types::{color::Color, square::Square};

static PAWN_ATTACKS: [[Bitboard; 64]; 2] = [
    step_attacks(&[(1, -1), (1, 1)]),
    step_attacks(&[(-1, -1), (-1, 1)]),
];

static KNIGHT_ATTACKS: [Bitboard; 64] = step_attacks(&[
    (-2, -1),
    (-2, 1),
    (-1, -2),
    (-1, 2),
    (1, -2),
    (1, 2),
    (2, -1),
    (2, 1),
]);

static KING_ATTACKS: [Bitboard; 64] = step_attacks(&[
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
]);

const fn step_attacks(offsets: &[(i8, i8)]) -> [Bitboard; 64] {
    let mut table = [Bitboard::EMPTY; 64];
    let mut sq: i8 = 0;

    while sq < 64 {
        let rank = sq / 8;
        let file = sq % 8;
        let mut bits = 0_u64;
        let mut i = 0;

        while i < offsets.len() {
            let (dr, df) = offsets[i];
            let r = rank + dr;
            let f = file + df;
            if r >= 0 && r < 8 && f >= 0 && f < 8 {
                bits |= 1_u64 << (r * 8 + f);
            }
            i += 1;
        }

        table[sq.cast_unsigned() as usize] = Bitboard::from_bits(bits);
        sq += 1;
    }

    table
}

#[inline]
pub fn pawn_attacks(color: Color, square: Square) -> Bitboard {
    let side = match color {
        Color::White => 0,
        Color::Black => 1,
    };
    PAWN_ATTACKS[side][square.index() as usize]
}

#[inline]
pub fn knight_attacks(square: Square) -> Bitboard {
    KNIGHT_ATTACKS[square.index() as usize]
}

#[inline]
pub fn king_attacks(square: Square) -> Bitboard {
    KING_ATTACKS[square.index() as usize]
}

#[cfg(test)]
mod tests {
    use moth_bitboard::bitboard::Bitboard;
    use moth_types::{color::Color, square::Square};

    use crate::attacks::{king_attacks, knight_attacks, pawn_attacks};

    #[allow(clippy::expect_used)]
    fn sq(index: u8) -> Square {
        Square::new(index).expect("square index out of range")
    }

    fn bb(squares: &[u8]) -> Bitboard {
        let mut out = Bitboard::EMPTY;
        for &index in squares {
            out = out.with_index(index);
        }
        out
    }

    #[test]
    fn white_pawn_attacks_from_center() {
        assert_eq!(pawn_attacks(Color::White, sq(28)), bb(&[35, 37]));
    }

    #[test]
    fn white_pawn_attacks_from_a_file_do_not_wrap() {
        assert_eq!(pawn_attacks(Color::White, sq(8)), bb(&[17]));
    }

    #[test]
    fn white_pawn_attacks_from_h_file_do_not_wrap() {
        assert_eq!(pawn_attacks(Color::White, sq(15)), bb(&[22]));
    }

    #[test]
    fn white_pawn_attacks_from_rank_8_are_empty() {
        assert_eq!(pawn_attacks(Color::White, sq(60)), Bitboard::EMPTY);
    }

    #[test]
    fn black_pawn_attacks_from_center() {
        assert_eq!(pawn_attacks(Color::Black, sq(36)), bb(&[27, 29]));
    }

    #[test]
    fn black_pawn_attacks_from_a_file_do_not_wrap() {
        assert_eq!(pawn_attacks(Color::Black, sq(48)), bb(&[41]));
    }

    #[test]
    fn black_pawn_attacks_from_h_file_do_not_wrap() {
        assert_eq!(pawn_attacks(Color::Black, sq(55)), bb(&[46]));
    }

    #[test]
    fn black_pawn_attacks_from_rank_1_are_empty() {
        assert_eq!(pawn_attacks(Color::Black, sq(3)), Bitboard::EMPTY);
    }

    #[test]
    fn knight_attacks_from_center_has_8_targets() {
        assert_eq!(
            knight_attacks(sq(27)),
            bb(&[17, 33, 10, 42, 12, 44, 21, 37])
        );
    }

    #[test]
    fn knight_attacks_from_a1_corner() {
        assert_eq!(knight_attacks(sq(0)), bb(&[17, 10]));
    }

    #[test]
    fn knight_attacks_from_h8_corner() {
        assert_eq!(knight_attacks(sq(63)), bb(&[46, 53]));
    }

    #[test]
    fn king_attacks_from_center_has_8_targets() {
        assert_eq!(king_attacks(sq(28)), bb(&[19, 20, 21, 27, 29, 35, 36, 37]));
    }

    #[test]
    fn king_attacks_from_a1_corner() {
        assert_eq!(king_attacks(sq(0)), bb(&[1, 8, 9]));
    }

    #[test]
    fn king_attacks_from_h8_corner() {
        assert_eq!(king_attacks(sq(63)), bb(&[62, 54, 55]));
    }
}
