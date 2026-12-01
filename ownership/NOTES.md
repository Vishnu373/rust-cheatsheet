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
- a region of memory where data can live **indefinitely**.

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
