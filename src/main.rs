mod board;
mod neural_network;
mod util;

const COLS: usize = 7;
const ROWS: usize = 6;

fn main() {
    let board_n: u64 = 15;
    let board_e: u64 = 12;
    let board_y: u64 = 19;

    let network = neural_network::Network::new(&[COLS * ROWS * 3, 42, 42, COLS]);
    let input_layer = board::board_to_input_array(board_n, board_e, board_y);
    util::print_layer(&input_layer, COLS, ROWS, 0);
    let output = network.forward(&input_layer);
    util::print_layer(&output, COLS, 1, 4);
    network.save_to_file("test.json").expect("Failed to save network to file");
}