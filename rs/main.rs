mod bitboard;
mod board;
mod castle;
mod color;
mod commands;
mod moves;
mod perft;
mod piece;
mod rng;
mod sigil;
mod square;

fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("bbviz") => commands::bbviz::bbviz(&mut args),
        Some("movedebug") => commands::movedebug::movedebug(&mut args),
        Some("perft") => commands::perft::perft(&mut args),
        Some(unk) => {
            println!("Unknown command: {}", unk);
        }
        None => {
            println!("Missing command");
        }
    }
}
