# Ownership

## Rust goals / safety
> **Ownership is about safety.**

1. ensure that there is **no undefined behaviour**.
2. prevent undefined behaviour at **compile time** instead of runtime.
    - avoid bugs in production => better **reliability**
    - checks at compile time => fewer runtime checks => better **performance**.

---

## Variable storing
- Variables live in **stack**.
    - Variables live in **frames**.
    - **Frame** is a mapping from variables to value within a single scope such as functions.
    - The frames are organized into stack.
    - **Note:** once the function returns the value. The variable goes out of scope or is deallocated / freed from memory.

**Example 1 & 2** - copying values. Each copy gets its own slot in the `main()` frame on the stack.
```rust
let a = 5;
let b = a;

let a_arr = [0; 1_000_000];
let b_arr = a_arr;
```

```mermaid
flowchart LR
    subgraph Stack
        subgraph main["main() frame"]
            a["a = 5"]
            b["b = 5"]
            a_arr["a_arr = [0, 0, ... 0]<br/>1,000,000 elements"]
            b_arr["b_arr = [0, 0, ... 0]<br/>1,000,000 elements (full copy)"]
        end
    end
    a -. copy .-> b
    a_arr -. copy .-> b_arr
```

---

## Heap & pointers
### Heap
- a region of memory (RAM) where data can live **indefinitely**.

### Pointers
- is a value that describes a **location in memory**.
- a way to transfer access to data **without copying**.
- **Advantage** - lesser memory usage.

**Example 3** - better approach for Example 2. `Box::new` puts the array on the heap. Only a pointer lives on the stack, so `let b1_arr = a1_arr;` copies the pointer, not the array, and `a1_arr` can no longer be used (moved).
```rust
let a1_arr = Box::new([0; 1_000_000]);
let b1_arr = a1_arr;
```

```mermaid
flowchart LR
    subgraph Stack
        subgraph main["main() frame"]
            a1["a1_arr (moved)"]
            b1["b1_arr"]
        end
    end
    subgraph Heap
        arr["[0, 0, ... 0]<br/>1,000,000 elements"]
    end
    a1 -.->|"pointer (invalid after move)"| arr
    b1 -- pointer --> arr
    style a1 stroke-dasharray: 2 2
```

---

## Memory management
- process of allocating and deallocating memory.
- It's managed automatically by Rust.
    - In case of stack frame,
        - When a function is called, Rust allocates memory for it.
        - When the function returns, Rust deallocates the memory which was assigned to it.
    - In case of heap, Rust deallocates the memory when its **owner** goes out of scope.

### Ownership
- Special case (Example 3)
    - When Rust deallocates the memory.
        - We might think it will deallocate twice (one for `a1_arr` and other one for `b1_arr`).
        - But in reality it only happens **once**, for `b1_arr`.
        - Because the ownership will be **moved** to `b1_arr`.
        - So, now `b1_arr` **owns** the heap memory allocated.


## Reference
- Type of pointer => Non-owning pointer.
    - A reference **borrows** the value without taking ownership, so the original variable stays usable.
    - Pointer -> you give the address of the variable (where the variable is present in memory but not the actual value).
- Useful scenario: Most of the time, you would want to access a defined variable more than once.
- But using a variable whose ownership has already been moved causes an error. This is where references help.
    - Check out the examples in [reference_example.rs](src/reference_example.rs)


### Dereferencing
- Reference is the address that points to a value.
- While dereference is following that address to get that value.
    - Use case: If you have a mutable variable assigned with some value,
        and you take a mutable reference (`&mut`) to it,
        then by dereferencing you can change the original variable's value.
        - Check out the Example 1 in [dereference_example.rs](src/dereference_example.rs)

    - Each layer of reference needs one more `*` to get to the value (e.g. `**b`).
        - Check out the Example 2 in [dereference_example.rs](src/dereference_example.rs)


## Aliasing
- Accessing same data through different variables.
- Check out Example 1 from [aliasing_example.rs](src/aliasing_example.rs)
- Why use alias?
    - Use data without moving it or copying it
    - Check out Example 2 from [aliasing_example.rs](src/aliasing_example.rs)

- However, according to pointer safety principle: data should never be aliased and mutated at the same time.
- Because mutating (e.g. `push`) can move the data to a new memory location, leaving the alias pointing at freed memory.
- Rust catches this at **compile time** and refuses to compile.
- Check out Example 3 from [aliasing_example.rs](src/aliasing_example.rs)
- The reference is called immutable or shared references.


## Mutable reference (unique reference)
- Provide temporary access to data without moving it.
- Check out Example from [mutable_reference_example.rs](src/mutable_reference_example.rs)

## Pointer safety principle
- Data must outlive all its references.
- Meaning the data must stay in memory as long as anything is pointing to or borrowing it.
- Otherwise, you get **dangling pointer** -> a reference to memory that has been already freed.
- Check out examples from [data_must_outlive_references_example.rs](src/data_must_outlive_references_example.rs).

## Common ownership errors and solutions
### 1. Returning a reference to the stack
```rust
fn return_a_string() -> &String {
    let s = String::from("Hello world");
    &s
}
```
- Issue -> `s` is freed when the function returns, so the returned reference would point to freed memory (dangling pointer).
- Here, the function owns `s`, but only a reference to it is passed to the caller.
- Check out the solutions in [fixing_ownership_errors_case1.rs](src/fixing_ownership_errors_case1.rs)

### 2. Not enough permissions
```rust
fn stringify_name_with_title(name: &Vec<String>) -> String {
    name.push(String::from("Esq."));
    let full = name.join(" ");
    full
}
```
- Issue -> `name` is passed as an immutable (shared) reference, which only has read permission.
- But `push()` requires write permission, since it adds a value to the existing vector.
- Check out the solutions in [fixing_ownership_errors_case2.rs](src/fixing_ownership_errors_case2.rs)
- Preferred fix (solution 4) -> keep the immutable reference, `join()` first, then `push_str(" Esq.")` onto the new string.

### 3. Mutating and aliasing
```rust
fn add_big_strings(dst: &mut Vec<String>, src: &[String]) {
    let largest: &String = dst.iter().max_by_key(|s| s.len()).unwrap();
    for s in src {
        if s.len() > largest.len() {
            dst.push(s.clone());
        }
    }
}
```
- Issue -> `largest` borrows `dst`, so `dst` loses write permission while `largest` is in use.
- `push()` could move `dst` to a new heap location, leaving `largest` pointing at freed memory.
- Preferred fix -> copy out only the length (`usize`), so nothing borrows `dst` while it's mutated.
- Check out the solutions in [fixing_ownership_errors_case3.rs](src/fixing_ownership_errors_case3.rs)