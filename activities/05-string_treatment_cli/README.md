# Activity 05 - String Treatment CLI

This activity is part of my Rust Study Lab and focuses on practical string manipulation in an interactive command-line application.

The project uses an interactive menu and a loop. Each option demonstrates a different string-treatment scenario, and option `6` uses `break` to exit the application.

## Goal

The goal of this exercise is to practice safe and reusable string operations with real-world-inspired examples:

1. String indices and slices.
2. Credit card formatting and masking.
3. Brazilian CPF formatting.
4. Brazilian CNPJ formatting.
5. Brazilian federative unit lookup.
6. Application exit.

## Directory name

Following the activity naming convention:

```text
05-string-treatment
```

## Project structure

```text
05-string-treatment/
├── Cargo.toml
├── README.md
└── src/
    └── main.rs
```

## Features

### 1. String indices and slices

This option demonstrates:

- `String::len()` and byte length.
- `&str` string slices.
- `get()` for safe range access.
- `is_char_boundary()`.
- `char_indices()` for inspecting UTF-8 character positions.

Rust string indices represent byte positions, not necessarily character positions. A slice must start and end at valid UTF-8 character boundaries. The `get()` method is used in this example to avoid panicking when a range is invalid. [web:44][web:46]

Example:

```text
Enter a word or phrase using ASCII characters: Rust

Byte length: 4
First five bytes, or fewer: Rust
Byte index 0 contains 'R'
Byte index 1 contains 'u'
Byte index 2 contains 's'
Byte index 3 contains 't'
```

The menu asks for ASCII text in this example so that byte indexing is easy to observe. The `char_indices()` output also demonstrates how character positions can differ from byte positions for UTF-8 text.

### 2. Credit card formatting

This option:

- Removes non-numeric characters.
- Checks that the example contains 16 digits.
- Groups the number into blocks of four digits.
- Masks all digits except the last four.

Example:

```text
Input: 4111 1111 1111 1111
Formatted card: 4111 1111 1111 1111
Masked card: **** **** **** 1111
```

This is only a formatting demonstration. It does not validate a card number, and production systems must avoid logging or exposing complete payment card numbers.

### 3. Brazil CPF

This option removes punctuation and formats 11 digits using the conventional pattern:

```text
000.000.000-00
```

Example:

```text
Input: 12345678909
Formatted CPF: 123.456.789-09
```

The program formats the value but does not validate the CPF check digits. A CPF is conventionally composed of 11 digits, with the final two digits used as verification digits. [web:43]

### 4. Brazil CNPJ

This option removes punctuation and formats 14 numeric digits using the conventional pattern:

```text
00.000.000/0000-00
```

Example:

```text
Input: 11222333000181
Formatted CNPJ: 11.222.333/0001-81
```

The program formats the value but does not validate the CNPJ check digits. The conventional numeric CNPJ contains 14 characters: an eight-character root, a four-character establishment identifier, and two check digits. [web:43][web:47]

> Note: current CNPJ requirements may evolve, including support for alphanumeric registrations. This educational example intentionally handles the traditional numeric format only.

### 5. Brazilian federative units

This option searches for a Brazilian federative unit using either:

- The two-letter UF abbreviation, such as `SP` or `RJ`.
- The full state name, such as `São Paulo` or `Rio de Janeiro`.

The example includes the 26 Brazilian states and the Federal District, totaling 27 federative units. Brazilian UF abbreviations use two letters, such as `SP` for São Paulo and `DF` for Distrito Federal. [web:48][web:55]

Example:

```text
Enter a UF abbreviation or state name: sp
Found: SP - São Paulo
```

## Rust concepts practiced

- `loop` for repeating the interactive menu.
- `break` for terminating the application.
- `match` for selecting the menu action.
- `String` for owned, mutable input.
- `&str` for borrowed string data.
- `&value[start..end]` for string slices.
- `.get()` for safer slice access.
- `.chars()` and `.char_indices()` for Unicode-aware iteration.
- `.filter()` and `.collect()` for removing unwanted characters.
- `.to_uppercase()` for case-insensitive lookup.
- Arrays and iterator methods.
- Functions with borrowed parameters.

## Important string concepts

### `String` versus `&str`

`String` owns its text and can grow or be modified:

```rust
let mut value = String::from("Rust");
value.push_str(" language");
```

`&str` is a borrowed string slice:

```rust
let value = String::from("Rust language");
let slice: &str = &value[0..4];
```

The slice does not own the text. It refers to part of the original `String`.

### Byte indices and UTF-8

Rust strings are UTF-8 encoded. Therefore, the following code can panic if the range cuts through a multi-byte character:

```rust
let text = String::from("ação");
// let invalid = &text[0..2];
```

Use valid character boundaries or safer approaches such as:

```rust
for (index, character) in text.char_indices() {
    println!("{}: {}", index, character);
}
```

## Input sanitization

The helper function `digits_only()` keeps only ASCII digits:

```rust
fn digits_only(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_digit())
        .collect()
}
```

This allows the user to enter values with punctuation or spaces while keeping only the digits needed for formatting.

## How to create the project

Create a new Cargo binary project:

```bash
cargo new 05-string-treatment
cd 05-string-treatment
```

Replace the generated `src/main.rs` with the provided `main.rs` file.

Replace the generated `Cargo.toml` with:

```toml
[package]
name = "string-treatment"
version = "0.1.0"
edition = "2021"

[dependencies]
```

## How to run

Run the application with Cargo:

```bash
cargo run
```

Check the code without running it:

```bash
cargo check
```

Format the source code:

```bash
cargo fmt
```

Run Clippy for additional suggestions:

```bash
cargo clippy
```

Build an optimized executable:

```bash
cargo build --release
```

## Example menu

```text
========================================
       STRING TREATMENT LAB
========================================
1 - Work with string indices
2 - Format a credit card number
3 - Format a Brazil CPF
4 - Format a Brazil CNPJ
5 - Find a Brazilian federative unit
6 - Exit
========================================
Choose an option:
```

The menu continues running inside a `loop`. Selecting option `6` executes `break`, which terminates the loop and exits the application.

## Notes

- The source code uses English names and messages for consistency with a professional GitHub workflow.
- The CPF and CNPJ options demonstrate formatting only; they do not implement official check-digit validation.
- The credit card option is intended only for safe local demonstrations using test data.
- Do not use real payment card numbers in source code, logs, screenshots, or test repositories.
- The numeric CNPJ formatter is intentionally limited to the traditional numeric representation.

## Next steps

- Add CPF check-digit validation.
- Add numeric CNPJ check-digit validation.
- Add support for alphanumeric CNPJ input.
- Replace the UF array with a dedicated struct containing abbreviation, name, region, and IBGE code.
- Add automated unit tests for each formatting function.
- Return `Result` values instead of silently handling all input errors inside the menu.
