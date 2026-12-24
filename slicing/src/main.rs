fn main() {
    // type is String
    let s = String::from("hello world");

    // From here, the s loses its write and own permission as it's being referenced by hello and world variable.
    let hello: &str = &s[0..5]; // contains metadata i.e., pointer address to "hello" in s and length = 5
    let hello2: &str = &s[..5]; // same as `hello`

    let world: &str = &s[6..11]; // contains metadata i.e., pointer address to "world" in s and length = 5
    let world2: &str = &s[6..]; // same as `world`

    let hello_world: &str = &s[..]; // entire string slice

    println!("{hello}");
    println!("{hello2}");

    println!("{world}");
    println!("{world2}");

    println!("{hello_world}");

    // string literal, type is &str; it's a string slice/reference
    let s2 = "hello world";

    println!("{s2}");

    // slicing applied to array
    let a = [1, 2, 3, 4, 5];
    let a_slice = &a[1..3];

    println!("{a_slice:?}");
}
