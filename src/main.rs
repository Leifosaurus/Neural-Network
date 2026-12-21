mod board;
mod neural_network;
mod util;
mod school;
mod colosseum;

const PATH_SOFT: &str = "soft/";

const COLS: usize = 7;
const ROWS: usize = 6;

//&[COLS * ROWS * 3, 42, 42, COLS]

fn main() {
    school::train_fittest_network(1000, 0.1, 10);

    let board_e: u64 = 0b00000000_00000000_00000000_00000000_00000000_00000000_00000000_00000111;
    let board_y: u64 = 0b00000000_00000000_00000000_00000000_00000000_00000000_00000000_01110000;
    let board_n: u64 = board_e | board_y;
    let input_layer = board::board_to_input_array(board_n, board_e, board_y);
    util::print_layer(&input_layer, COLS, ROWS, 0);
    let new_network = neural_network::Network::load_from_file(&format!("{}best.json", PATH_SOFT)).expect("Failed to load network from file");
    let output = new_network.forward(&input_layer);

    println!("Output: {:?}", output);
}