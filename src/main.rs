mod vector;

pub use vector::*;

fn main() {
    let vector = vecd![1,1,1];

    for i in 0..vector.len {
        println!("{}",vector[i]);
    }
}
