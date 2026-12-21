use crate::{COLS, ROWS};

pub fn board_to_input_array(board_n: u64, board_e: u64, board_y: u64) -> [f32; 3 * ROWS * COLS] {
    let mut out = [0.0; 3 * ROWS * COLS];
    let boards: [u64; 3] = [board_n, board_e, board_y];
    for i in 0..3 {
        let mut board = boards[i];
        for row in 0..ROWS {
            for col in 0..COLS {
                out[i * ROWS * COLS + row * COLS + col] = (board & 1) as f32;
                board >>= 1;
            }
            board >>= 1;
        }
    }
    return out.into_iter().rev().collect::<Vec<f32>>().try_into().unwrap();
}

pub fn check_winner(board: u64) -> bool {
    let directions = [1, 8, 7, 9];
    for &direction in &directions {
        let mut temp_board = board;
        for _ in 0..3 {
            temp_board &= board >> direction;
        }
        if temp_board != 0 {
            return true;
        }
    }
    return false;
}

pub fn get_height(board: u64, col: usize) -> usize {
    let board = board >> col;
    for i in 0..ROWS {
        if board >> (i * 8) & 1 == 0 {
            return i;
        }
    }
    return ROWS;
}
