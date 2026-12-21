use crate::neural_network;
use crate::colosseum;
use crate::{PATH_SOFT};


pub fn train_fittest_network(iteration: u32, mutation_rate: f32, fighters: u32) -> neural_network::Network {
    //let network = neural_network::Network::new(&[crate::COLS * crate::ROWS * 3, 42, 42, crate::COLS]);
    //network.save_to_file("best.json").expect("Failed to save network");
    let mut new_network = neural_network::Network::load_from_file(&format!("{}best.json", PATH_SOFT)).expect("Failed to load network from file");
    new_network.version += 1;
    new_network.save_to_file(&format!("{}soft_{}.json", PATH_SOFT, new_network.version)).expect("Failed to save network");

    let mut networks = Vec::new();
    for _ in 0..fighters {
        let mut network = new_network.clone();
        mutate(&mut network, mutation_rate);
        networks.push(network);
    }

    for _ in 0..iteration {
        networks = simple_survival_of_the_fittest(networks, mutation_rate);
    }
    let best_network = &networks[0];
    best_network.save_to_file(&format!("{}best.json", PATH_SOFT)).expect("Failed to save network");
    return best_network.clone();
}

fn simple_survival_of_the_fittest(networks: Vec<neural_network::Network>, mutation_rate: f32) -> Vec<neural_network::Network> {
    let round = 3;
    let mut score = vec![0; networks.len()];
    for _ in 0..round {
        for i in 0..networks.len() {
            for j in 0..networks.len() {
                if i != j {
                    let (win1, win2) = colosseum::fight(&networks[i], &networks[j]);
                    if win1 {
                        score[i] += 1;
                    } else if win2 {
                        score[j] += 1;
                    } else {
                        println!("Draw between network {} and network {}", i, j);
                    }
                }
            }
        }
    }
    let mut networks_with_scores: Vec<(neural_network::Network, i32)> = networks.into_iter().zip(score.into_iter()).collect();
    networks_with_scores.sort_by(|a, b| b.1.cmp(&a.1));
    let networks: Vec<neural_network::Network> = networks_with_scores.into_iter().map(|(network, _)| network).collect();

    let survivors = networks.len() / 2;
    let mut new_generation = networks[..survivors].to_vec();
    for i in 0..survivors {
        let mut child = new_generation[i].clone();
        mutate(&mut child, mutation_rate);
        new_generation.push(child);
    }
    return new_generation;
}


fn mutate(network: &mut neural_network::Network, mutation_rate: f32) {
    for layer in &mut network.layers {
        for i in 0..layer.weights.len() {
            for j in 0..layer.weights[i].len() {
                let mutation_amount = rand::random::<f32>() * 2.0 * mutation_rate - mutation_rate;
                layer.weights[i][j] += mutation_amount;
            }
        }
        for i in 0..layer.biases.len() {
            let mutation_amount = rand::random::<f32>() * 2.0 * mutation_rate - mutation_rate;
            layer.biases[i] += mutation_amount;
        }
    }
}