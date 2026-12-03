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
    for m in moves.unsorted_iter() {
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

#[cfg(test)]
#[rustfmt::skip::macros(perft_test)]
mod tests {
    use crate::rng;

    use super::*;

    macro_rules! perft_test {
        ( $name:ident, $fen:expr, $depth:expr, $expected:expr ) => {
            #[test]
            fn $name() {
                let mut board = Board::new_with_fen($fen, &mut rng::deterministic()).unwrap();
                assert_eq!(perft(&mut board, $depth), $expected);
            }
        };
    }

    perft_test!(starting, "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1", 6, 119060324);

    // https://www.chessprogramming.org/Perft_Results
    perft_test!(kiwipete, "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1", 5, 193690690);
    perft_test!(cp3, "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 6, 11030083);
    perft_test!(cp4m, "r2q1rk1/pP1p2pp/Q4n2/bbp1p3/Np6/1B3NBn/pPPP1PPP/R3K2R b KQ - 0 1", 5, 15833292);
    perft_test!(cp5, "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8", 4, 2103487);

    // https://gist.github.com/peterellisjones/8c46c28141c162d1d8a0f0badbc9cff9
    perft_test!(pej1, "r6r/1b2k1bq/8/8/7B/8/8/R3K2R b KQ - 3 2", 1, 8);
    perft_test!(pej2, "8/8/8/2k5/2pP4/8/B7/4K3 b - d3 0 3", 1, 8);
    perft_test!(pej3, "r1bqkbnr/pppppppp/n7/8/8/P7/1PPPPPPP/RNBQKBNR w KQkq - 2 2", 1, 19);
    perft_test!(pej4, "r3k2r/p1pp1pb1/bn2Qnp1/2qPN3/1p2P3/2N5/PPPBBPPP/R3K2R b KQkq - 3 2", 1, 5);
    perft_test!(pej5, "2kr3r/p1ppqpb1/bn2Qnp1/3PN3/1p2P3/2N5/PPPBBPPP/R3K2R b KQ - 3 2", 1, 44);
    perft_test!(pej6, "rnb2k1r/pp1Pbppp/2p5/q7/2B5/8/PPPQNnPP/RNB1K2R w KQ - 3 9", 1, 39);
    perft_test!(pej7, "2r5/3pk3/8/2P5/8/2K5/8/8 w - - 5 4", 1, 9);
    perft_test!(pej8, "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8", 3, 62379);
    perft_test!(pej9, "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10", 3, 89890);
    perft_test!(pej10, "3k4/3p4/8/K1P4r/8/8/8/8 b - - 0 1", 6, 1134888);
    perft_test!(pej11, "8/8/4k3/8/2p5/8/B2P2K1/8 w - - 0 1", 6, 1015133);
    perft_test!(pej12, "8/8/1k6/2b5/2pP4/8/5K2/8 b - d3 0 1", 6, 1440467);
    perft_test!(pej13, "5k2/8/8/8/8/8/8/4K2R w K - 0 1", 6, 661072);
    perft_test!(pej14, "3k4/8/8/8/8/8/8/R3K3 w Q - 0 1", 6, 803711);
    perft_test!(pej15, "r3k2r/1b4bq/8/8/8/8/7B/R3K2R w KQkq - 0 1", 4, 1274206);
    perft_test!(pej16, "r3k2r/8/3Q4/8/8/5q2/8/R3K2R b KQkq - 0 1", 4, 1720476);
    perft_test!(pej17, "2K2r2/4P3/8/8/8/8/8/3k4 w - - 0 1", 6, 3821001);
    perft_test!(pej18, "8/8/1P2K3/8/2n5/1q6/8/5k2 b - - 0 1", 5, 1004658);
    perft_test!(pej19, "4k3/1P6/8/8/8/8/K7/8 w - - 0 1", 6, 217342);
    perft_test!(pej20, "8/P1k5/K7/8/8/8/8/8 w - - 0 1", 6, 92683);
    perft_test!(pej21, "K1k5/8/P7/8/8/8/8/8 w - - 0 1", 6, 2217);
    perft_test!(pej22, "8/k1P5/8/1K6/8/8/8/8 w - - 0 1", 7, 567584);
    perft_test!(pej23, "8/8/2k5/5q2/5n2/8/5K2/8 b - - 0 1", 4, 23527);

    // https://github.com/peterellisjones/rust_move_gen/blob/master/src/gen/mod.rs
    perft_test!(rmg1, "5k2/8/8/q7/8/2Q5/8/4K3 w - -", 1, 8);
    perft_test!(rmg2, "5k2/5pb1/5Q1B/8/8/8/8/4K3 b - - 1 1", 1, 3);
    perft_test!(rmg3, "4k3/8/5r2/8/8/8/4PPpP/5K2 w - - 0 1", 1, 3);
    perft_test!(rmg4, "4k3/3pq3/4Q3/1B2N3/1p2P3/2N5/PPPB1PP1/R3K2R b KQ - 0 1", 1, 5);
    perft_test!(rmg5, "8/8/8/6k1/4Pp2/8/8/K1B5 b - e3 0 1", 1, 7);
    perft_test!(rmg6, "8/8/8/8/R3Ppk1/8/8/K7 b - e3 0 1", 1, 7);
    perft_test!(rmg7, "4k3/3NqQ2/8/8/8/8/4p3/4K3 b - - 0 1", 1, 4);
    perft_test!(rmg8, "8/8/5k2/8/4Pp2/8/8/4KR2 b - e3 0 1", 1, 8);

    perft_test!(regression_two_snipers, "k7/8/8/r1b2P1K/8/8/8/8 w - - 0 1", 1, 6);
    perft_test!(regression_castling_check, "8/8/8/8/8/8/8/k3K2R w K - 0 1", 2, 39);
}
