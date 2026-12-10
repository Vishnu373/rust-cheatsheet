// Solution 1 - move ownership of string 's' out of the function
// Now the function caller will own 's'
fn return_owned() -> String {
    let s = String::from("Hello world");
    s
}

// Solution 2 - use string literal which makes it live forever
// Useful when the value will never change
fn return_static() -> &'static str {
    "Hello world"
}

// Solution 3 - delay borrow-checking until runtime by using garbage collection.
// Rc or reference counter pointer -> clones a pointer (not the actual data) that points to s.
/*
- Each Rc clone bumps a reference counter up by 1, and dropping an Rc lowers it by 1. When the counter hits 0, no owners are left.
- Once the last Rc goes out of scope and is dropped, Rust frees the underlying data from memory.
*/
use std::rc::Rc;
fn return_rc() -> Rc<String> {
    let s = Rc::new(String::from("Hello world"));
    Rc::clone(&s)
}

// Solution 4 - the caller provides a slot to put the string using a mutable reference
fn fill_string(output: &mut String) {
    output.replace_range(.., "Hello world");
}

fn main() {
    // Solution 1
    let mut s1 = return_owned();
    s1.push('!');
    println!("{s1}"); // Hello world!

    // Solution 2
    let s2: &'static str = return_static();
    println!("{s2}");

    // Solution 3
    let s3 = return_rc();
    let s3_clone = Rc::clone(&s3);
    println!("{s3} {s3_clone}");
    println!("count = {}", Rc::strong_count(&s3));

    // Solution 4
    let mut s4 = String::new(); // the slot
    fill_string(&mut s4); // caller passes the mutable reference to it
    println!("{s4}");
}
