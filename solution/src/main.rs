mod engine;
mod parser;
mod state;
mod strategy;

use parser::Parser;
use std::io;

fn main() {
    let stdin = io::stdin();
    let mut parser = Parser::new(stdin.lock());

    let player = match parser.parse_player_init() {
        Some(p) => p,
        None => return, // Could not determine player, exit
    };

    loop {
        let state = match parser.parse_anfield(player) {
            Some(s) => s,
            None => break, // EOF or malformed input
        };

        let piece = match parser.parse_piece() {
            Some(p) => p,
            None => break,
        };

        let best_move = strategy::find_best_move(&state, &piece);

        match best_move {
            Some((x, y)) => println!("{} {}", x, y),
            None => println!("0 0"), // Fallback if no valid move exists
        }
    }
}
