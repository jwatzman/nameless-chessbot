use crate::{
    board::Board,
    moves::{list::Movelist, mgen},
};

pub fn perft(board: &mut Board, depth: usize) -> usize {
    if depth == 0 {
        return 1;
    }

    let mut moves = Movelist::new();
    mgen::all(&mut moves, &board);

    let mut nodes = 0usize;
    for m in moves.into_simple_iter() {
        if !mgen::is_legal(&board, m) {
            continue;
        }

        if depth == 1 {
            nodes += 1;
        } else {
            let (gives_check, z) = if cfg!(debug_assertions) {
                (mgen::gives_check(&board, m), board.zobrist())
            } else {
                (false, 0u64)
            };

            let u = board.make_move(m);
            debug_assert_eq!(gives_check, board.is_in_check());

            nodes += perft(board, depth - 1);
            board.unmake_move(u);

            debug_assert_eq!(z, board.zobrist());
        }
    }

    nodes
}
