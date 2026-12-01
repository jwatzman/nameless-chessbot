use crate::{
    bitboard::Bitboard,
    board::Board,
    color::Color,
    moves::{magic, tables},
    piece::Piece,
    square::Square,
};

pub fn attackers(board: &Board, attacker: Color, sq: Square, occ: Bitboard) -> Bitboard {
    let rook_attacks = magic::rook_attacks(sq, occ);
    let bishop_attacks = magic::bishop_attacks(sq, occ);

    (tables::KNIGHT_ATTACKS[sq] & board.board(attacker, Piece::Knight))
        | (tables::KING_ATTACKS[sq] & board.board(attacker, Piece::King))
        | (rook_attacks & board.board(attacker, Piece::Rook))
        | (rook_attacks & board.board(attacker, Piece::Queen))
        | (bishop_attacks & board.board(attacker, Piece::Bishop))
        | (bishop_attacks & board.board(attacker, Piece::Queen))
        | (tables::PAWN_ATTACKS[!attacker][sq] & board.board(attacker, Piece::Pawn))
}

pub fn pinned(board: &Board, color: Color) -> Bitboard {
    // We compute pinned pieces using an algorithm inspired by Stockfish:
    // - compute "snipers": the enemy sliding pieces which could hit the king if
    //   there were no other pieces in the way (empty occupancy to movemagic)
    // - compute "targets": everything that could get in the way of the sniper
    //   to the king (i.e., anything except the snipers or the king)
    // - for each sniper, if there is exactly one target in the area between the
    //   sniper and the king, and that piece is our piece, then it is pinned
    //
    // When doing movegen, if a piece is pinned, moving it is only legal if its
    // destination is the same ray from the king to its source location (since
    // its pinning attacker must be further along that ray, that means it stays
    // in between the two).

    let king_sq = board.board(color, Piece::King).only_sq();
    let king_bishop = magic::bishop_attacks(king_sq, Bitboard(0));
    let king_rook = magic::rook_attacks(king_sq, Bitboard(0));

    let bishop_snipers =
        king_bishop & (board.board(!color, Piece::Bishop) | board.board(!color, Piece::Queen));
    let rook_snipers =
        king_rook & (board.board(!color, Piece::Rook) | board.board(!color, Piece::Queen));
    let snipers = bishop_snipers | rook_snipers;

    let targets = board.full_composite() & !snipers & !board.board(color, Piece::King);

    let mut pinned = Bitboard(0);
    for sniper_sq in snipers.square_iterator() {
        let between = tables::RAYCAST[king_sq][sniper_sq] & tables::RAYCAST[sniper_sq][king_sq];
        let hits = targets & between;
        if hits.exactly_one_bit() && (hits & board.composite_board(color)).is_nonempty() {
            pinned |= hits;
        }
    }

    pinned
}
