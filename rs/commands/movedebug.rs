use std::io::prelude::*;

use crate::{
    board::Board,
    moves::{Move, list::Movelist, mgen},
    rng,
};

pub fn movedebug(_args: &mut dyn Iterator<Item = String>) {
    // TODO: accept a fen.

    let mut stdin_lines = std::io::stdin().lock().lines();

    let mut board = Board::new(&mut rng::deterministic());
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
}

fn find_move(l: &Movelist, s: &str) -> Option<Move> {
    for m in l.unsorted_iter() {
        if m.to_string().eq(s) {
            return Some(m);
        }
    }

    None
}
