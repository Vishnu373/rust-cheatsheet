// Example - Without reference
/*
fn main() {
    let m1 = String::from("Hello");
    let m2 = String::from("World");
    greet(m1, m2); // The values of m1 and m2 are moved to greet() arguments.
    let s = format!("{} {}", m1, m2); // Error: m1 and m2 were moved into greet().
}

fn greet(g1: String, g2: String) {
    println!("{} {}", g1, g2);
}
*/    

// Same example with reference
fn main() {
    let m1 = String::from("Hello");
    let m2 = String::from("World");
    greet(&m1, &m2); // the reference to the variables m1 and m2 is passed not the actual value.
    let s = format!("{} {}", m1, m2);
}

fn greet(g1: &String, g2: &String) {
    println!("{} {}", g1, g2);
}
