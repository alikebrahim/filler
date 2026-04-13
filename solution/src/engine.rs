use crate::state::{GameState, Piece};

pub fn is_valid_placement(
    state: &GameState,
    piece: &Piece,
    start_x: usize,
    start_y: usize,
) -> bool {
    let mut overlap_count = 0;

    for &(offset_x, offset_y) in &piece.cells {
        let x = start_x + offset_x;
        let y = start_y + offset_y;

        if x >= state.width || y >= state.height {
            return false;
        }

        let cell = state.grid[y][x];

        if state.my_player.is_my_cell(cell) {
            overlap_count += 1;
        } else if state.my_player.is_opp_cell(cell) {
            return false;
        } else if cell != '.' {
            // Some unexpected obstacle
            return false;
        }
    }

    overlap_count == 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Player;

    fn create_test_state() -> GameState {
        let mut grid = vec![vec!['.'; 5]; 5];
        grid[2][2] = '@'; // Player 1
        grid[4][4] = '$'; // Player 2
        GameState {
            width: 5,
            height: 5,
            grid,
            my_player: Player::Player1,
            opp_player: Player::Player2,
        }
    }

    #[test]
    fn test_valid_placement() {
        let state = create_test_state();
        let piece = Piece {
            width: 2,
            height: 1,
            cells: vec![(0, 0), (1, 0)],
        };
        // Place piece such that (1, 0) of piece lands on (2, 2) of grid
        assert!(is_valid_placement(&state, &piece, 1, 2));
    }

    #[test]
    fn test_invalid_placement_no_overlap() {
        let state = create_test_state();
        let piece = Piece {
            width: 2,
            height: 1,
            cells: vec![(0, 0), (1, 0)],
        };
        // Place piece completely on empty space
        assert!(!is_valid_placement(&state, &piece, 0, 0));
    }

    #[test]
    fn test_invalid_placement_too_many_overlaps() {
        let mut state = create_test_state();
        state.grid[2][1] = '@'; // Add another Player 1 piece
        let piece = Piece {
            width: 2,
            height: 1,
            cells: vec![(0, 0), (1, 0)],
        };
        // Place piece such that both cells overlap player 1 territory
        assert!(!is_valid_placement(&state, &piece, 1, 2));
    }

    #[test]
    fn test_invalid_placement_opponent_overlap() {
        let mut state = create_test_state();
        state.grid[2][3] = '$'; // Opponent is right next to Player 1
        let piece = Piece {
            width: 2,
            height: 1,
            cells: vec![(0, 0), (1, 0)],
        };
        // Piece overlaps Player 1 and Opponent
        assert!(!is_valid_placement(&state, &piece, 2, 2));
    }

    #[test]
    fn test_invalid_placement_out_of_bounds() {
        let state = create_test_state();
        let piece = Piece {
            width: 2,
            height: 1,
            cells: vec![(0, 0), (1, 0)],
        };
        // Try placing off the right edge
        assert!(!is_valid_placement(&state, &piece, 4, 2));
    }
}
