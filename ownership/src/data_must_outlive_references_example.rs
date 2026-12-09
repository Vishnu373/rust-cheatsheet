// Example 4
fn first(names: &Vec<String>) -> &String {
    &names[0]
}

// Example 5
/*
fn shorter(a: &str, b: &str) -> &str {
    if a.len() < b.len() { a } else { b }
}
*/  

// Example 6 - flow permission
/*
Flow permission
- By adding the lifetime specifier, we tell the compiler that the function's output may come from either parameter.
- Lifetime specifier - ('x) 
- Check the function call line for rest.
*/
fn shorter_v2<'x>(a: &'x str, b: &'x str) -> &'x str {
    if a.len() < b.len() { a } else { b }
}

fn main() {
    // Example 1
    let name1 = String::from("Bob"); // name owns the data
    let r1 = &name1; // r borrows it, doesn't own it
    println!("{}", r1);


    // Example 2 - the owner disappears - Error
    /*
    let r2;
    {
        let name2 = String::from("Bob");
        r2 = &name2;
    } // name2 is only available within the brackets (its scope is only inside the brackets).
    println!("{}", r2);
    */

    // Example 3 - dropping something that's borrowed - Error
    /*
    let name3 = String::from("Bob"); // name3 owns the data
    let r3 = &name3; // r3 borrows it
    drop(name3); // drop() requires own permission. Due to r3 borrowing data of name3, name3 temporarily lost own permission. Thus, you can't free the memory of name3.
    println!("{}", r3);
    */

    // Example 4 - rust handles the reference without any error | usual case, shown here to explain example 5
    let names = vec![String::from("Bob"), String::from("Alice")];
    let f = first(&names);
    println!("{}", f);

    // Example 5 - Rust can't tell which input `result` points to
    /*
    Explanation:-
    Inside shorter(), both a and b are alive.
    However, once shorter() returns its result to `result` (in main()):
    - If `result` points to a, the compiler must check that a's owner is alive.
    - If `result` points to b, the compiler must check that b's owner is alive.

    Which one it is is only known at runtime (a.len() < b.len()), so the compiler can't decide which owner to check.
    Hence the error: missing lifetime specifier.
    A lifetime label ('x) fixes this, so Rust can catch dangling references at compile time instead of at runtime.
    */
    /*
    let name01 = String::from("Bob");
    let name02 = String::from("Alice");

    let result = shorter(&name01, &name02);

    println!("{}", result);
    */

    // Example 6 - Example 5 fixed
    let name01 = String::from("Bob");
    let name02 = String::from("Alexander");

    /*
    Because the output may flow from both inputs, result borrows from both name01 and name02 while it's alive.
    Both owners are therefore "lent out" and lose their own permission.
    */
    let result = shorter_v2(&name01, &name02);

    println!("{}", result);


}
