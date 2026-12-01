fn read(y: bool) {
    if y {
        println!("y  is true");
    }
}

fn main() {
    // safe
    let x = true;
    read(x);

    // unsafe. Reason: read() expects a boolean value.
    // However, line 14, x is passed as argument before it's defined. 
    read(x);
    let x = true;

    // Copying values
    // In case of copy, the value is copied separately as frames inside the stack.
    // Meaning, there will a frame a = 5 and b = 5 (since b = a).
    // Example 1
    let a = 5;
    let b = a;

    // Same concept applies here.
    // However, this is going to take lot more memory than the above example.
    // Example 2
    /*
    let a_arr = [0; 1_000_000];
    let b_arr = a_arr;
    */

    // Example 3: Better approach for Example 2 - utilize heap
    /*
    let a1_arr = Box::new([0; 1_000_000]);
    let b1_arr = a1_arr;
    */

}
