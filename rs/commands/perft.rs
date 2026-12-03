use std::time::Instant;

use crate::{board::Board, perft, rng};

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

    let mut board = Board::new_with_fen(&starting_fen, &mut rng::deterministic()).unwrap();

    let i = Instant::now();
    let nodes = perft::perft(&mut board, depth);
    let d = i.elapsed();

    println!("{} nodes", nodes);
    println!("{:.2} seconds", d.as_secs_f64());
}
