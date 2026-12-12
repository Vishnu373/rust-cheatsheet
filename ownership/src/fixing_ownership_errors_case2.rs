/*
Solution 1 (discouraged) - take a mutable reference. The caller's vector gets changed.
Why discouraged: functions should not mutate their inputs if the caller would not expect it.
Here, the expected behaviour of the function is to join the values in the vector to create the full name.

What we want:
- The final string to have "Esq." at the end. One way to achieve it is by using push().
- But since we are passing a mutable reference to the vector, the function call modifies the original vector permanently.
- Thus, it's discouraged.
*/
fn stringify_mut(name: &mut Vec<String>) -> String {
    name.push(String::from("Esq."));
    let full = name.join(" ");
    full
}

// Solution 2 (discouraged) - take ownership. The caller loses the vector.
/*
Why discouraged: a function should rarely take ownership of heap data (like Vec or String) when it only needs to read it.
`name` now owns the vector passed in (`v2` from main()).
After the function call, `name` gets freed.
*/
fn stringify_owned(mut name: Vec<String>) -> String {
    name.push(String::from("Esq."));
    let full = name.join(" ");
    full
}

// Solution 3 - keep the immutable reference. Then, clone `name`. Works, but copies every string.
/*
- The function clones the vector and pushes "Esq." onto the clone.
- The original is never written to, and the clone is dropped when the function ends.
- The cost is a full copy of every string.
*/
fn stringify_clone(name: &Vec<String>) -> String {
    let mut name_clone = name.clone();
    name_clone.push(String::from("Esq."));
    let full = name_clone.join(" ");
    full
}

// Solution 4 (preferred) - keep the immutable reference and append after joining.
/*
The function never modifies a vector at all.
- It joins the original into a new string and appends " Esq." to that string.
- There is no copy of the vector.
*/
fn stringify_append(name: &Vec<String>) -> String {
    let mut full = name.join(" ");
    full.push_str(" Esq.");
    full
}

fn main() {
    // Solution 1
    let mut v1 = vec![String::from("Ferris"), String::from("Crab")];
    let r1 = stringify_mut(&mut v1);
    println!("{r1}");
    println!("{:?}", v1);

    // Solution 2
    let v2 = vec![String::from("Ferris"), String::from("Crab")];
    let r2 = stringify_owned(v2); // v2 moved into the function param `name`, and it is freed at the end of the call
    println!("{r2}");
    // println!("{:?}", v2); // error: borrow of moved value

    // Solution 3
    let v3 = vec![String::from("Ferris"), String::from("Crab")];
    let r3 = stringify_clone(&v3);
    println!("{r3}");
    println!("{:?}", v3);

    // Solution 4
    let v4 = vec![String::from("Ferris"), String::from("Crab")];
    let r4 = stringify_append(&v4);
    println!("{r4}");
    println!("{:?}", v4);
}
