use crate::state::{GameState, Piece, Player};
use std::io::{self, BufRead};

pub struct Parser<R> {
    lines: io::Lines<R>,
}

impl<R: BufRead> Parser<R> {
    pub fn new(reader: R) -> Self {
        Parser {
            lines: reader.lines(),
        }
    }

    pub fn parse_player_init(&mut self) -> Option<Player> {
        let line = self.lines.next()?.ok()?;
        // e.g. $$$ exec p1 : [robots/bender]
        if line.contains("p1") {
            Some(Player::Player1)
        } else if line.contains("p2") {
            Some(Player::Player2)
        } else {
            None
        }
    }

    pub fn parse_anfield(&mut self, my_player: Player) -> Option<GameState> {
        let line = self.lines.next()?.ok()?;
        if !line.starts_with("Anfield ") {
            return None;
        }

        // Parse width and height
        let parts: Vec<&str> = line.trim_end_matches(':').split_whitespace().collect();
        if parts.len() < 3 {
            return None;
        }

        // Format is Anfield W H:
        let width: usize = parts[1].parse().ok()?;
        let height: usize = parts[2].parse().ok()?;

        // Skip headers (the column numbers line)
        let _ = self.lines.next()?.ok()?;

        let mut grid = Vec::with_capacity(height);
        for _ in 0..height {
            let row_line = self.lines.next()?.ok()?;
            // skip prefix like "000 "
            let parts: Vec<&str> = row_line.split_whitespace().collect();
            if parts.len() >= 2 {
                let row_chars: Vec<char> = parts[1].chars().collect();
                grid.push(row_chars);
            } else {
                return None;
            }
        }

        let opp_player = match my_player {
            Player::Player1 => Player::Player2,
            Player::Player2 => Player::Player1,
        };

        Some(GameState {
            width,
            height,
            grid,
            my_player,
            opp_player,
        })
    }

    pub fn parse_piece(&mut self) -> Option<Piece> {
        let line = self.lines.next()?.ok()?;
        if !line.starts_with("Piece ") {
            return None;
        }

        // Format is Piece W H:
        let parts: Vec<&str> = line.trim_end_matches(':').split_whitespace().collect();
        if parts.len() < 3 {
            return None;
        }
        let width: usize = parts[1].parse().ok()?;
        let height: usize = parts[2].parse().ok()?;

        let mut cells = Vec::new();
        for y in 0..height {
            let row_line = self.lines.next()?.ok()?;
            for (x, ch) in row_line.chars().enumerate() {
                if ch != '.' {
                    cells.push((x, y));
                }
            }
        }

        Some(Piece {
            width,
            height,
            cells,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_parse_player() {
        let input = "$$$ exec p1 : [robots/bender]\n";
        let cursor = Cursor::new(input);
        let mut parser = Parser::new(cursor);
        assert_eq!(parser.parse_player_init(), Some(Player::Player1));
    }

    #[test]
    fn test_parse_anfield() {
        let input = "\
Anfield 20 15:
    01234567890123456789
000 ....................
001 ....................
002 .........@..........
003 ....................
004 ....................
005 ....................
006 ....................
007 ....................
008 ....................
009 ....................
010 ....................
011 ....................
012 .........$..........
013 ....................
014 ....................
";
        let cursor = Cursor::new(input);
        let mut parser = Parser::new(cursor);
        let state = parser.parse_anfield(Player::Player1).unwrap();
        assert_eq!(state.width, 20);
        assert_eq!(state.height, 15);
        assert_eq!(state.my_player, Player::Player1);
        assert_eq!(state.opp_player, Player::Player2);
        assert_eq!(state.grid[2][9], '@');
        assert_eq!(state.grid[12][9], '$');
    }

    #[test]
    fn test_parse_piece() {
        let input = "\
Piece 4 1:
.OO.
";
        let cursor = Cursor::new(input);
        let mut parser = Parser::new(cursor);
        let piece = parser.parse_piece().unwrap();
        assert_eq!(piece.width, 4);
        assert_eq!(piece.height, 1);
        assert_eq!(piece.cells, vec![(1, 0), (2, 0)]);
    }
}
