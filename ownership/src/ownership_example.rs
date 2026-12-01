fn print_name(name: String) -> String {
    println!("Hello {}", name);
    name
}

fn consume(name: String) {
    println!("Consuming!...{}", name);
} // `name` is dropped here, so the heap memory is freed

fn main() {
    let name = String::from("Alice"); // 1. `name` owns the heap memory

    // 2. Ownership moves from `name` into print_name, then back out to `name_moved`
    let name_moved = print_name(name);

    // Independent copy with its own heap memory
    let name_backup = name_moved.clone();

    // 3. Ownership moves from `name_moved` into consume, which frees it
    consume(name_moved);

    // println!("{}", name);       // error: moved into print_name
    // println!("{}", name_moved); // error: moved into consume
    println!("{}", name_backup);   // fine, still owns its own memory
}