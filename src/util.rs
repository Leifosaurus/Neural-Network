pub fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

pub fn print_layer(layer: &[f64], cols: usize, rows: usize, decimal_places: usize) {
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