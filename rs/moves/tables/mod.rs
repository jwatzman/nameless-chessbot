use crate::{bitboard::Bitboard, color::ByColor, square::BySquare};

mod offsets;
mod raycast;

pub static KING_ATTACKS: BySquare<Bitboard> = offsets::king_attacks();
pub static KNIGHT_ATTACKS: BySquare<Bitboard> = offsets::knight_attacks();
pub static PAWN_ATTACKS: ByColor<BySquare<Bitboard>> = offsets::pawn_attacks();
pub static RAYCAST: BySquare<BySquare<Bitboard>> = raycast::raycasts();

#[cfg(test)]
mod tests {
    use crate::{color::Color, square::Square};

    use super::*;

    #[test]
    fn smoke_attacks() {
        let sq = Square::new_from_idx(36);
        assert_eq!(KING_ATTACKS[sq].0, 0x382838000000);
        assert_eq!(KNIGHT_ATTACKS[sq].0, 0x28440044280000);
        assert_eq!(PAWN_ATTACKS[Color::White][sq].0, 0x280000000000);
        assert_eq!(PAWN_ATTACKS[Color::Black][sq].0, 0x28000000);
    }

    #[test]
    fn smoke_raycast() {
        let src = Square::new_from_row_col(1, 1);
        let dest1 = Square::new_from_row_col(1, 4);
        let dest2 = Square::new_from_row_col(5, 5);
        assert_eq!(RAYCAST[src][dest1].0, 0xfe00);
        assert_eq!(RAYCAST[src][dest2].0, 0x8040201008040200);
    }
}
