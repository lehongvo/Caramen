use std::cell::Cell;
fn main() {
    let hop = Cell::new(false);

    let a = hop.replace(true);
    println!("nhận {a}, hộp {}", hop.get());

    let b = hop.replace(true);
    println!("nhận {b}, hộp {}", hop.get());
}
