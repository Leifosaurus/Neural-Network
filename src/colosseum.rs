use crate::neural_network::Network;
use crate::board::check_winner;



pub fn fight(network_1: &Network, network_2: &Network) -> (bool, bool) {
    let mut board_e: u64 = 0;
    let mut board_y: u64 = 0;
    let mut board_n: u64 = 0;
    let mask = 0b00000000_00000000_01111111_01111111_01111111_01111111_01111111_01111111;

    loop {
        let input_layer = crate::board::board_to_input_array(board_n, board_e, board_y);
        let output = network_1.forward(&input_layer);
        let mut best_move = 0;
        let mut best_value = f32::MIN;
        for (i, &value) in output.iter().enumerate() {
            if value > best_value && crate::board::get_height(board_n, i) < crate::ROWS {
                best_value = value;
                best_move = i;
            }
        }
        board_e |= 1 << (crate::board::get_height(board_n, best_move) * 8 + best_move);
        board_n |= 1 << (crate::board::get_height(board_n, best_move) * 8 + best_move);

        if check_winner(board_e) {
            return (true, false);
        }
        if check_winner(board_y) {
            return (false, true);
        }
        if board_n ^ mask == 0 {
            return (false, false);
        }

        let input_layer = crate::board::board_to_input_array(board_n, board_e, board_y);
        let output = network_2.forward(&input_layer);
        let mut best_move = 0;
        let mut best_value = f32::MIN;
        for (i, &value) in output.iter().enumerate() {
            if value > best_value && crate::board::get_height(board_n, i) < crate::ROWS {
                best_value = value;
                best_move = i;
            }
        }
        board_y |= 1 << (crate::board::get_height(board_n, best_move) * 8 + best_move);
        board_n |= 1 << (crate::board::get_height(board_n, best_move) * 8 + best_move);

        if check_winner(board_e) {
            return (true, false);
        }
        if check_winner(board_y) {
            return (false, true);
        }
        if board_n ^ mask == 0 {
            return (false, false);
        }
    }
}