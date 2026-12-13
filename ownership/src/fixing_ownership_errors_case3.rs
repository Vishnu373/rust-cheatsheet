// Solution 1 - clone the largest string. `largest` is owned, so it no longer borrows dst.
// Cost - allocates and copies an extra string.
fn add_big_strings_clone(dst: &mut Vec<String>, src: &[String]) {
    let largest: String = dst.iter().max_by_key(|s| s.len()).unwrap().clone();
    for s in src {
        if s.len() > largest.len() {
            dst.push(s.clone());
        }
    }
}

// Solution 2 - keep the reference, but finish using it before mutating dst.
// Cost - allocates an extra vector.
fn add_big_strings_extend(dst: &mut Vec<String>, src: &[String]) {
    let largest: &String = dst.iter().max_by_key(|s| s.len()).unwrap();
    let to_add: Vec<String> = src
        .iter()
        .filter(|s| s.len() > largest.len())
        .cloned()
        .collect();
    dst.extend(to_add);
}

// Solution 3 (recommended) - copy out only the length.
fn add_big_strings_len(dst: &mut Vec<String>, src: &[String]) {
    let largest_len: usize = dst.iter().max_by_key(|s| s.len()).unwrap().len();
    for s in src {
        if s.len() > largest_len {
            dst.push(s.clone());
        }
    }
}

fn main() {
    let src = vec![
        String::from("cc"),
        String::from("dddd"),
        String::from("eeeee"),
    ];

    // Solution 1
    let mut d1 = vec![String::from("a"), String::from("bbb")];
    add_big_strings_clone(&mut d1, &src);
    println!("{d1:?}");

    // Solution 2
    let mut d2 = vec![String::from("a"), String::from("bbb")];
    add_big_strings_extend(&mut d2, &src);
    println!("{d2:?}");

    // Solution 3
    let mut d3 = vec![String::from("a"), String::from("bbb")];
    add_big_strings_len(&mut d3, &src);
    println!("{d3:?}");
}
