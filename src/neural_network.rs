use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

use crate::util::sigmoid;
use crate::util;
use crate::{COLS, ROWS};

const PATH: &str = "data/Neural_Network/";

#[derive(Serialize, Deserialize, PartialEq, Clone)]
pub struct Network {
    pub version: u32,
    pub(crate) layers: Vec<Layer>,
}
#[derive(Serialize, Deserialize, PartialEq, Clone)]
pub struct Layer {
    pub weights: Vec<Vec<f32>>,
    pub biases: Vec<f32>,
}

// Network implementation
impl Network {
    pub fn new(layer_sizes: &[usize]) -> Self {
        let mut layers = Vec::new();
        for i in 0..layer_sizes.len() - 1 {
            let input_size = layer_sizes[i];
            let output_size = layer_sizes[i + 1];
            layers.push(Layer::new(input_size, output_size));
        }
        return Network { version: 0, layers };
    }
    pub fn forward(&self, input: &[f32]) -> Vec<f32> {
        let mut activations = input.to_vec();
        for layer in &self.layers {
            activations = layer.forward(&activations);
        }
        return activations;
    }
    pub fn save_to_file(&self, filename: &str) -> std::io::Result<()> {
        let path = Path::new(PATH).join(filename);
        let serialized = serde_json::to_string_pretty(&self).unwrap();
        fs::write(path, serialized)?;
        Ok(())
    }
    pub fn load_from_file(filename: &str) -> std::io::Result<Self> {
        let path = Path::new(PATH).join(filename);
        let serialized = fs::read_to_string(path)?;
        let network: Network = serde_json::from_str(&serialized).unwrap();
        Ok(network)
    }
}

// Layer implementation
impl Layer {
    fn new(input_size: usize, output_size: usize) -> Self {
        let weights = vec![vec![0.0; input_size]; output_size];
        let biases = vec![0.0; output_size];
        return Layer { weights, biases };
    }
    fn forward(&self, input: &[f32]) -> Vec<f32> {
        let mut output = vec![0.0; self.biases.len()];
        for (j, bias) in self.biases.iter().enumerate() {
            output[j] = *bias;
            for (i, weight) in self.weights[j].iter().enumerate() {
                output[j] += weight * input[i];
            }
            output[j] = sigmoid(output[j]);
        }
        //util::print_layer(&output, COLS, ROWS, 2);
        return output;
    }
}