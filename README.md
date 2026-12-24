# Rust Cheatsheet

> **Reference** - [https://doc.rust-lang.org/book/](https://doc.rust-lang.org/book/)

- **cargo** - rust package manager; adding dependencies; running the file etc.
- **crate** - packages of code. (Eg:- libraries, standalone program)

---

## Creating a new project/directory
```bash
cargo new project_name
```

## Make a project cargo specific format
```bash
cd project_folder
cargo init
```

## Building a project
Meaning converting the human readable code to machine code.
```bash
cargo build
```

## Build and compile/run the code
Meaning conversion + executing the file.
```bash
cargo run
```

## Check for errors
```bash
cargo check
```

## When the application is ready for release
Creates the release files (like the .exe or installer files etc)
```bash
cargo build --release
```

---

## Lessons
- [1. Variables](variables)
- [2. Data types](data_types)
- [3. Functions - statements and expressions](functions)
- [4. Conditional statements - if, else if and else](conditional_statements)
- [5. Loops - loop, while and for](loops)
- [6. Ownership - safety, move, heap and stack](ownership)
    - [6.1. Ownership example](ownership/src/ownership_example.rs)
    - [6.2. Reference](ownership/src/reference_example.rs)
    - [6.3. Dereference](ownership/src/dereference_example.rs)
    - [6.4. Aliasing - Need for aliasing, why aliasing and mutation together isn't allowed](ownership/src/aliasing_example.rs)
    - [6.5. Mutable reference](ownership/src/mutable_reference_example.rs)
    - [6.6. Pointer safety principle - outlive references](ownership/src/data_must_outlive_references_example.rs)
    - 6.7 Common ownership errors and fixes
        - [6.7.1. Reference](ownership/src/fixing_ownership_errors_case1.rs)
        - [6.7.2. Permission](ownership/src/fixing_ownership_errors_case2.rs)
        - [6.7.3. Mutating and aliasing](ownership/src/fixing_ownership_errors_case3.rs)
- [7. Slicing](slicing)