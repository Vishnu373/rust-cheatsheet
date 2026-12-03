// Example 1
fn apply_discount(amount: &mut i32) {
    if *amount > 100 {
        *amount /= 2;      // dereference to change the original variable
    }
}

fn main() {
    // Example 1 continued
    let mut price = 250; // mutable variable
    println!("Original price: {price}");
    apply_discount(&mut price); // takes a mutable reference
    println!("Discounted price: {price}");

    // Example 2 - Each extra layer of reference needs one more star
    let x = 5;
    let a = &x; // reference to x -> *a
    let b = &a; // reference to a -> **b
    let c = &b; // reference to b -> ***c

    println!("Values of a, b, c: {} {} {}", *a, **b, ***c);
}

