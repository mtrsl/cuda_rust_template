use library::add_vectors;

fn main() {
    let a = [1.0, 2.0, 3.0, 4.0, 5.0];
    let b = [2.3, 1.2, 4.5, 6.6, 5.8];

    let c = add_vectors(&a, &b);
    
    println!("{c:?}");
}
