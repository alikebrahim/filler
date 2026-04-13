use crate::engine::is_valid_placement;
use crate::state::{GameState, Piece};
use std::collections::VecDeque;

pub fn find_best_move(state: &GameState, piece: &Piece) -> Option<(usize, usize)> {
    let heatmap = generate_heatmap(state);

    let mut best_move = None;
    let mut best_score = i32::MIN;

    for y in 0..state.height {
        for x in 0..state.width {
            if is_valid_placement(state, piece, x, y) {
                let score = evaluate_placement(piece, x, y, &heatmap);
                if score > best_score {
                    best_score = score;
                    best_move = Some((x, y));
                }
            }
        }
    }

    best_move
}

fn generate_heatmap(state: &GameState) -> Vec<Vec<i32>> {
    let mut heatmap = vec![vec![-1; state.width]; state.height];
    let mut queue = VecDeque::new();

    // Initialize the queue with all opponent cells
    for y in 0..state.height {
        for x in 0..state.width {
            if state.opp_player.is_my_cell(state.grid[y][x]) {
                heatmap[y][x] = 0;
                queue.push_back((x, y));
            }
        }
    }

    // BFS to calculate distances (8 directions for smoother gradient)
    let directions: [(isize, isize); 8] = [
        (0, 1),
        (1, 0),
        (0, -1),
        (-1, 0),
        (1, 1),
        (1, -1),
        (-1, 1),
        (-1, -1),
    ];
    let mut max_dist = 0;

    while let Some((cx, cy)) = queue.pop_front() {
        let current_dist = heatmap[cy][cx];

        for &(dx, dy) in &directions {
            let nx = cx as isize + dx;
            let ny = cy as isize + dy;

            if nx >= 0 && ny >= 0 && nx < state.width as isize && ny < state.height as isize {
                let nx = nx as usize;
                let ny = ny as usize;

                if heatmap[ny][nx] == -1 {
                    heatmap[ny][nx] = current_dist + 1;
                    max_dist = max_dist.max(current_dist + 1);
                    queue.push_back((nx, ny));
                }
            }
        }
    }

    // Invert distances so that cells closer to the opponent have higher scores.
    for y in 0..state.height {
        for x in 0..state.width {
            if heatmap[y][x] != -1 {
                heatmap[y][x] = max_dist - heatmap[y][x];
            } else {
                heatmap[y][x] = 0; // Unreachable
            }
        }
    }

    heatmap
}

fn evaluate_placement(piece: &Piece, start_x: usize, start_y: usize, heatmap: &[Vec<i32>]) -> i32 {
    let mut score = 0;

    for &(offset_x, offset_y) in &piece.cells {
        let x = start_x + offset_x;
        let y = start_y + offset_y;
        score += heatmap[y][x];
    }

    score
}
