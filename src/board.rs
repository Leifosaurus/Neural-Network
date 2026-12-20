use crate::{COLS, ROWS};

pub fn board_to_input_array(board_n: u64, board_e: u64, board_y: u64) -> [f64; 3 * ROWS * COLS] {
    let mut out = [0.0; 3 * ROWS * COLS];
    let boards: [u64; 3] = [!board_n, board_e, board_y];
    for i in 0..3 {
        let mut board = boards[i];
        for row in 0..ROWS {
            for col in 0..COLS {
                out[i * ROWS * COLS + row * COLS + col] = (board & 1) as f64;
                board >>= 1;
            }
            board >>= 1;
        }
    }
    return out.into_iter().rev().collect::<Vec<f64>>().try_into().unwrap();
}