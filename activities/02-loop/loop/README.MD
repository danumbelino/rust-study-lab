# Activity - Multiplication Table

This activity is part of my Rust Study Lab and focuses on reading user input, converting text into numbers, and using loops to generate a multiplication table.

## Goal

The goal of this exercise is to create a program that asks the user for a number and displays its multiplication table from 1 to 10.

## What I practiced

- Importing the `std::io` module
- Reading user input with `stdin().read_line()`
- Storing input in a mutable `String`
- Removing whitespace with `.trim()`
- Converting text into an integer with `.parse()`
- Handling input errors with `.expect()`
- Using a `for` loop with an inclusive range
- Performing multiplication operations
- Formatting output with `println!`

## Expected result

The program asks the user to enter a number and then displays the corresponding multiplication table.

For example, if the user enters `2`, the expected output includes:

```text
1 x 2 = 2
2 x 2 = 4
3 x 2 = 6
...
10 x 2 = 20
```

## Program flow

1. Create an empty `String` to store the user input.
2. Ask the user to enter a multiplication table number.
3. Read the input from standard input.
4. Remove whitespace and convert the input into an `i32`.
5. Iterate from 1 to 10 using a `for` loop.
6. Multiply each value by the selected number.
7. Display each result in a formatted message.

## Rust concepts

The loop uses the inclusive range `1..=10`, which includes both the starting value and the ending value. This allows the program to generate all ten lines of the multiplication table. [web:17]

The `read_line` method reads a line from standard input and appends it to the provided `String`. The `.trim()` method removes the newline and other surrounding whitespace before the value is parsed. [web:1]

## How to run

If this exercise is inside a Cargo project, run:

```bash
cargo run
```

If you want to compile it manually, you can use:

```bash
rustc src/main.rs -o loop
./02-loop
```

## Notes

- Variable names are written in English for consistency with a professional workflow.
- The program currently expects a valid integer as input.
- If the user enters invalid text, the program terminates with an error message from `.expect()`.
- The exercise intentionally uses a simple structure to reinforce the fundamentals of input handling and loops.

## Next step

- Handle invalid input without terminating the program.
- Allow the user to generate multiple tables.
- Create a reusable function for displaying the table.
- Add a menu with an option to exit the program.
- Improve the output formatting for command-line use.

