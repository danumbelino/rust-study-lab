# Activity - Static Memory, Stack, Heap, Ownership, and Borrowing

This activity is part of my Rust Study Lab and demonstrates how Rust manages memory while working with ownership, references, borrowing, `String`, and `&str` string slices.

The example is intentionally didactic and uses detailed comments to explain the concepts and syntax step by step.

## Goal

The goal of this exercise is to understand how different types of data are stored and accessed in Rust, including:

- Static memory.
- Stack memory.
- Heap memory.
- Ownership and move semantics.
- Immutable and mutable borrowing.
- Referencing with `&`.
- Dereferencing with `*`.
- The difference between `String` and `&str`.
- Recursive functions that borrow heap-allocated data.

## What I practiced

- Declaring constants with `const`.
- Declaring static values with `static`.
- Using values stored in stack memory.
- Working with heap-allocated data through `String`.
- Passing ownership to functions.
- Returning ownership from functions.
- Creating immutable references with `&`.
- Creating mutable references with `&mut`.
- Accessing a referenced value with `*`.
- Creating string slices with `&text[start..end]`.
- Converting a `String` into a `&str` with `.as_str()`.
- Using recursive functions with a clear stopping condition.
- Understanding how borrowing allows access without transferring ownership.

## Memory concepts

### Static memory

The example defines the following values:

```rust
const APPLICATION_NAME: &str = "Rust Memory Lab";
static VERSION: &str = "1.0.0";
```

Both values are available throughout the program's execution. String literals have a `'static` lifetime because they are embedded in the program's binary and remain available for its entire lifetime.

### Stack memory

Simple values with a known size, such as `i32` and `bool`, are commonly stored directly on the stack:

```rust
let number: i32 = 42;
let active: bool = true;
```

Local variables are automatically removed when their scope ends.

### Heap memory

A `String` stores its text data on the heap and keeps management information such as a pointer, length, and capacity:

```rust
let message = String::from("Hello");
```

The `String` value owns the allocated text and is responsible for releasing it when it goes out of scope.

## Ownership

Each Rust value has an owner. When ownership is moved, the original variable can no longer be used:

```rust
let first = String::from("Rust");
let second = first;

// println!("{}", first); // Error: value was moved
```

To create an independent copy of a `String`, use `.clone()`:

```rust
let first = String::from("Rust");
let second = first.clone();
```

The example also demonstrates transferring ownership to a function and returning it to the caller.

## References and borrowing

A reference provides access to a value without transferring ownership:

```rust
let message = String::from("Hello");
let reference = &message;
```

The `reference` variable borrows `message`. The original owner remains responsible for the value.

### Immutable borrowing

Multiple immutable references can coexist because they can only read the value:

```rust
let language = String::from("Rust");

let first_reference = &language;
let second_reference = &language;
```

### Mutable borrowing

A mutable reference allows the borrowed value to be modified:

```rust
let mut language = String::from("Rust");
let mutable_reference = &mut language;

mutable_reference.push_str(" programming");
```

Rust allows only one active mutable reference at a time. A mutable reference cannot coexist with active immutable references to the same value.

## Referencing and dereferencing

Referencing uses the `&` operator:

```rust
let number = 42;
let reference = &number;
```

Dereferencing uses the `*` operator to access the value behind the reference:

```rust
let value = *reference;
```

In this example, `reference` points to `number`, while `*reference` accesses the value `42`.

## `String` and `&str`

| Type | Ownership | Mutable or growable | Example |
|---|---|---:|---|
| `String` | Owns its text data | Yes | `String::from("Hello")` |
| `&str` | Borrows text data | No | `"Hello"` or `&text[0..5]` |

Use `String` when the program needs to own, modify, or grow the text. Use `&str` when a function only needs to read text without taking ownership.

The example demonstrates both forms:

```rust
let text = String::from("Hello from Rust");

let slice: &str = &text[0..5];
let complete_text: &str = text.as_str();
```

The slice `&text[0..5]` borrows part of the original `String`. It does not create a new owned string.

> String slices use byte indexes. The selected range must respect valid UTF-8 character boundaries.

## Recursive function

The example includes a recursive function that displays each character of a `String`:

```rust
fn recursive_display(value: &String, index: usize) {
    if index >= value.len() {
        return;
    }

    if let Some(character) = value.chars().nth(index) {
        println!("Character {}: {}", index, character);
    }

    recursive_display(value, index + 1);
}
```

The function receives `&String`, so it borrows the value instead of taking ownership. The recursion stops when the index reaches the length of the string.

## Program structure

The program is organized into small functions, with each function demonstrating a specific concept:

- `stack_example()` demonstrates local stack values and dereferencing.
- `heap_example()` demonstrates `String`, mutable borrowing, and `&str` slices.
- `ownership_example()` demonstrates cloning, moving, and returning ownership.
- `recursive_display()` demonstrates recursion and immutable borrowing.
- `immutable_borrowing_example()` demonstrates multiple immutable references.
- `mutable_borrowing_example()` demonstrates exclusive mutable borrowing.

## How to run

If this exercise is inside a Cargo project, run:

```bash
cargo run
```

If you want to compile it manually, use:

```bash
rustc src/main.rs -o activity06
./activity06
```

## Notes

- Variable and function names are written in English for consistency with a professional workflow.
- The code prioritizes clarity and learning over maximum conciseness.
- The comments explain the ownership and borrowing rules directly next to the relevant syntax.
- The recursive function is included for educational purposes.
- For very large inputs, an iterator or a regular loop is generally more appropriate than recursion because excessive recursion can consume stack space.

## Next step

- Replace the recursive character display with an iterator-based implementation.
- Compare `&String` and `&str` in more generic function signatures.
- Experiment with `Box<T>` to explicitly place values on the heap.
- Create examples using `Vec<String>` and slices such as `&[String]`.
- Add unit tests for the ownership-independent calculation functions.
