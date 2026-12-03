use std::io::prelude::*;

use crate::{
    board::Board,
    moves::{Move, list::Movelist, mgen},
    rng,
};

pub fn movedebug(args: &mut dyn Iterator<Item = String>) {
    let starting_fen = match args.next() {
        None => Board::STARTING_FEN.to_owned(),
        Some(s) => s,
    };

    let mut board = Board::new_with_fen(&starting_fen, &mut rng::deterministic()).unwrap();

    let mut stdin_lines = std::io::stdin().lock().lines();
    loop {
        println!("{}", &board);

        let mut l = Movelist::new();
        mgen::all(&mut l, &board);

        println!("Legal moves:");
        for m in l.unsorted_iter() {
            if mgen::is_legal(&board, m) {
                println!("{}", m);
            }
        }

        print!("Move: ");
        std::io::stdout().flush().unwrap();
        let input = match stdin_lines.next() {
            Some(Ok(s)) => s,
            _ => return,
        };

        match input.as_str() {
            "debug" => {
                println!("{:?}", board);
            }
            _ => {
                let m = match find_move(&l, &input) {
                    Some(m) => m,
                    None => {
                        println!("Invalid move\n");
                        continue;
                    }
                };

                board.make_move(m);
                println!();
            }
        };
    }
}

fn find_move(l: &Movelist, s: &str) -> Option<Move> {
    for m in l.unsorted_iter() {
        if m.to_string().eq(s) {
            return Some(m);
        }
    }

    None
}
