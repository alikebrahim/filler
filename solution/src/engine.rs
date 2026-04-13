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
