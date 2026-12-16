use lmath::vector::*;

fn main() {
    let v = vec![2.0,-1.0,2.0,2.0,1.0,0.0,2.0];
    let v1: VecD = (&v[..]).into();

    let u = vec![1.0,3.0,0.0,-2.0,1.0,4.0,-1.0];
    let u1: VecD = (&u[..]).into();

    println!("dot: {}",v1.dot(&u1))
}
