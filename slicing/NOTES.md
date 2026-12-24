# String slice (&str)
- reference to a part of a string.
- Format -> `[starting_index..ending_index]`
    - By default, starting_index = 0
    - By default, ending_index = length of the string (the end index itself is excluded)
- They're fat pointers -> pointers with metadata.
    - Metadata:
        - `ptr` -> address of the substring
        - `len` -> length of the substring

## String literal
- It's stored in program binary (stored on SSD or HDD)
    - It's loaded into RAM when you run it.
    - Deallocated from RAM once the run is complete.
    - But stays in binary for next run.
