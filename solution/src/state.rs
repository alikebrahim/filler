#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Player {
    Player1, // '@', 'a'
    Player2, // '$', 's'
}

impl Player {
    pub fn is_my_cell(&self, cell: char) -> bool {
        match self {
            Player::Player1 => cell == '@' || cell == 'a',
            Player::Player2 => cell == '$' || cell == 's',
        }
    }

    pub fn is_opp_cell(&self, cell: char) -> bool {
        match self {
            Player::Player1 => cell == '$' || cell == 's',
            Player::Player2 => cell == '@' || cell == 'a',
        }
    }
}

#[derive(Debug, Clone)]
pub struct GameState {
    pub width: usize,
    pub height: usize,
    pub grid: Vec<Vec<char>>,
    pub my_player: Player,
    pub opp_player: Player,
}

#[derive(Debug, Clone)]
pub struct Piece {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<(usize, usize)>, // relative (x, y) of solid cells only
}
