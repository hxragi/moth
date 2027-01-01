use moth_bitboard::bitboard::Bitboard;
use moth_types::square::Square;

type Table = [[Bitboard; 64]; 64];

struct RayTables {
    between: Table,
    line: Table,
}

static TABLES: RayTables = build_tables();

const fn ray(
    mut rank: i8,
    mut file: i8,
    step_rank: i8,
    step_file: i8,
    target: Option<(i8, i8)>,
) -> u64 {
    let mut bits = 0_u64;
    rank += step_rank;
    file += step_file;

    while rank.cast_unsigned() < 8 && file.cast_unsigned() < 8 {
        if let Some((target_rank, target_file)) = target
            && rank == target_rank
            && file == target_file
        {
            break;
        }
        bits |= 1_u64 << (rank * 8 + file);
        rank += step_rank;
        file += step_file;
    }

    bits
}

#[allow(clippy::large_stack_arrays)]
const fn build_tables() -> RayTables {
    let mut between = [[Bitboard::EMPTY; 64]; 64];
    let mut line = [[Bitboard::EMPTY; 64]; 64];

    let mut from: i8 = 0;
    while from < 64 {
        let from_rank = from / 8;
        let from_file = from % 8;
        let from_index = from.cast_unsigned() as usize;

        let mut to = from + 1;
        while to < 64 {
            let to_rank = to / 8;
            let to_file = to % 8;
            let delta_rank = to_rank - from_rank;
            let delta_file = to_file - from_file;

            if delta_rank == 0 || delta_file == 0 || delta_rank.abs() == delta_file.abs() {
                let step_rank = delta_rank.signum();
                let step_file = delta_file.signum();
                let to_index = to.cast_unsigned() as usize;

                let between_mask = Bitboard::from_bits(ray(
                    from_rank,
                    from_file,
                    step_rank,
                    step_file,
                    Some((to_rank, to_file)),
                ));
                let line_mask = Bitboard::from_bits(
                    (1_u64 << from)
                        | ray(from_rank, from_file, step_rank, step_file, None)
                        | ray(from_rank, from_file, -step_rank, -step_file, None),
                );

                between[from_index][to_index] = between_mask;
                between[to_index][from_index] = between_mask;
                line[from_index][to_index] = line_mask;
                line[to_index][from_index] = line_mask;
            }
            to += 1;
        }
        from += 1;
    }

    RayTables { between, line }
}

#[inline]
#[must_use]
pub fn between(from: Square, to: Square) -> Bitboard {
    TABLES.between[from.index() as usize][to.index() as usize]
}

#[inline]
#[must_use]
pub fn line(from: Square, to: Square) -> Bitboard {
    TABLES.line[from.index() as usize][to.index() as usize]
}

#[cfg(test)]
mod tests {
    use moth_bitboard::bitboard::Bitboard;
    use moth_types::square::Square;

    use crate::rays::{between, line};

    #[allow(clippy::expect_used)]
    fn square(index: u8) -> Square {
        Square::new(index).expect("square index out of range")
    }

    fn bitboard(squares: &[u8]) -> Bitboard {
        let mut out = Bitboard::EMPTY;
        for &index in squares {
            out = out.with_index(index);
        }
        out
    }

    #[test]
    fn invariants_hold_for_all_pairs() {
        for first in 0..64 {
            for second in 0..64 {
                let first_square = square(first);
                let second_square = square(second);
                let between_mask = between(first_square, second_square);
                let line_mask = line(first_square, second_square);
                assert_eq!(between_mask, between(second_square, first_square));
                assert_eq!(line_mask, line(second_square, first_square));
                assert_eq!(between_mask.intersect(line_mask), between_mask);

                let endpoints = bitboard(&[first, second]);
                if first == second {
                    assert_eq!(between_mask, Bitboard::EMPTY);
                    assert_eq!(line_mask, Bitboard::EMPTY);
                } else if line_mask != Bitboard::EMPTY {
                    assert_eq!(line_mask.intersect(endpoints), endpoints);
                    assert_eq!(between_mask.intersect(endpoints), Bitboard::EMPTY);
                }
            }
        }
    }

    #[test]
    fn between_same_square_is_empty() {
        assert_eq!(between(square(28), square(28)), Bitboard::EMPTY);
    }

    #[test]
    fn line_same_square_is_empty() {
        assert_eq!(line(square(28), square(28)), Bitboard::EMPTY);
    }

    #[test]
    fn between_non_aligned_is_empty() {
        assert_eq!(between(square(0), square(17)), Bitboard::EMPTY);
    }

    #[test]
    fn line_non_aligned_is_empty() {
        assert_eq!(line(square(0), square(17)), Bitboard::EMPTY);
    }

    #[test]
    fn between_adjacent_squares_is_empty() {
        assert_eq!(between(square(28), square(36)), Bitboard::EMPTY);
    }

    #[test]
    fn between_rank() {
        assert_eq!(between(square(0), square(4)), bitboard(&[1, 2, 3]));
    }

    #[test]
    fn between_file() {
        assert_eq!(between(square(10), square(42)), bitboard(&[18, 26, 34]));
    }

    #[test]
    fn between_diagonal() {
        assert_eq!(between(square(0), square(36)), bitboard(&[9, 18, 27]));
    }

    #[test]
    fn between_anti_diagonal() {
        assert_eq!(between(square(7), square(28)), bitboard(&[14, 21]));
    }

    #[test]
    fn line_rank() {
        assert_eq!(
            line(square(1), square(5)),
            bitboard(&[0, 1, 2, 3, 4, 5, 6, 7])
        );
    }

    #[test]
    fn line_file() {
        assert_eq!(
            line(square(8), square(48)),
            bitboard(&[0, 8, 16, 24, 32, 40, 48, 56])
        );
    }

    #[test]
    fn line_diagonal() {
        assert_eq!(
            line(square(18), square(45)),
            bitboard(&[0, 9, 18, 27, 36, 45, 54, 63])
        );
    }

    #[test]
    fn line_anti_diagonal() {
        assert_eq!(
            line(square(21), square(42)),
            bitboard(&[7, 14, 21, 28, 35, 42, 49, 56])
        );
    }
}
