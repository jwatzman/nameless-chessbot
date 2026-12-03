use std::time::Instant;

use crate::{
    board::Board,
    moves::{list::Movelist, mgen},
    perft, rng,
};

pub fn perft(args: &mut dyn Iterator<Item = String>) -> () {
    let depth_str = match args.next() {
        Some(s) => s,
        None => {
            print!("perft: missing depth");
            return;
        }
    };

    let depth = match depth_str.parse() {
        Err(_) => {
            println!("perft: invalid depth {}", depth_str);
            return;
        }
        Ok(n) => n,
    };

    let starting_fen = match args.next() {
        None => Board::STARTING_FEN.to_owned(),
        Some(s) => s,
    };

    let trace = match args.next().as_deref() {
        Some("trace") => true,
        _ => false,
    };

    let mut board = Board::new_with_fen(&starting_fen, &mut rng::deterministic()).unwrap();

    if trace {
        let mut moves = Movelist::new();
        mgen::all(&mut moves, &board);
        for m in moves.unsorted_iter() {
            if !mgen::is_legal(&board, m) {
                continue;
            }

            let u = board.make_move(m);
            println!("{} -> {}", m, board.fen());

            let nodes = perft::perft(&mut board, depth - 1);
            println!("{} nodes", nodes);

            board.unmake_move(u);
        }
    } else {
        let i = Instant::now();
        let nodes = perft::perft(&mut board, depth);
        let d = i.elapsed();

        println!("{} nodes", nodes);
        println!("{:.2} seconds", d.as_secs_f64());
    }
}
