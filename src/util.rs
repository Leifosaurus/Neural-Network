use crate::{COLS, ROWS};

pub fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

pub fn print_layer(layer: &[f32], cols: usize, rows: usize, decimal_places: usize) {
    for (i, val) in layer.iter().enumerate() {
        print!("{:.*} ", decimal_places, val);
        if (i + 1) % cols == 0 {
            println!();
        }
        if (i + 1) % (cols * rows) == 0 {
            println!();
        }
    }
    println!();
}

pub fn print_board(board_e: u64, board_y: u64) {
    for row in (0..ROWS).rev() {
        for col in (0..COLS).rev() {
            let bitshift = row * 8 + col;
            let e_bit = (board_e >> bitshift) & 1;
            let y_bit = (board_y >> bitshift) & 1;
            if e_bit == 1 {
                print!("E ");
            } else if y_bit == 1 {
                print!("Y ");
            } else {
                print!("_ ");
            }
        }
        println!();
    }
}