fn main() {
    let mut v: Vec<i32> = vec![1, 2, 3]; // v has read and write permission. It owns the vector.
    let num: &mut i32 = &mut v[2]; // num has read and write permission on index 2 of the vector but doesn't own it.

    *num += 1; // num has write permission, so it can change the value through the reference

    println!("Third element is {}", *num);
    println!("Vector is now {:?}", v);
}
