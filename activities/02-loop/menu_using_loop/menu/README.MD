# Activity 03 - Interactive Loop and Menu

This activity is part of my Rust Study Lab and focuses on creating an interactive command-line menu using loops, user input, pattern matching, and flow control.

## Goal

The goal of this exercise is to build a simple interactive menu that continuously asks the user to select an option, processes the input, displays a corresponding message, and exits when the user chooses the exit option.

## What I practiced

- Creating an infinite loop with `loop`
- Reading user input with `std::io::stdin().read_line()`
- Storing input in a mutable `String`
- Removing whitespace with `.trim()`
- Converting text input into an integer with `.parse()`
- Handling parsing errors with `match`
- Using `continue` to restart the loop after invalid input
- Using `break` to exit the loop
- Matching choices with the `match` expression
- Handling invalid menu options with `_`

Rust's `read_line` function reads a line from standard input and appends it to the provided `String`, including the trailing newline when one is present. For this reason, `.trim()` is used before parsing the input. [doc.rust-lang](https://doc.rust-lang.org/std/io/struct.Stdin.html)

## Expected result

The program displays a menu with three options:

```text
1
2
3 to exit
```

The user can select an option:

- Option `1` displays a confirmation message for option 1.
- Option `2` displays a confirmation message for option 2.
- Option `3` displays an exit message and terminates the program.
- Any other number displays an invalid option message.
- Non-numeric input displays an error message and asks the user to try again.

The `loop` expression creates a potentially infinite loop, while `break` immediately terminates it when the user selects option `3`. [doc.rust-lang](https://doc.rust-lang.org/reference/expressions/loop-expr.html)

## Program flow

1. The program starts an infinite `loop`.
2. The menu is displayed to the user.
3. A line is read from standard input.
4. The input is trimmed and converted to an `i32`.
5. If parsing fails, an error message is displayed and `continue` starts the next iteration.
6. The parsed value is evaluated using `match`.
7. The selected action is executed.
8. The program exits when the user enters `3`.

## Example

```text
Please enter a number:

1
2
3 to exit

2

2 - You selected option 2
```

When the user enters `3`, the program displays:

```text
3 - Exiting...
```

## How to run

If this exercise is inside a Cargo project, run:

```bash
cargo run
```

If you want to compile it manually, you can use:

```bash
rustc src/main.rs -o activity03
./activity03
```

## Notes

- Variable names are written in English for consistency with a professional workflow.
- The `match` expression makes the menu logic explicit and readable.
- The `continue` statement allows the program to recover from invalid text input without terminating.
- The `break` statement is used to exit the loop when the user chooses option `3`.
- The logic is intentionally simple and provides a foundation for future command-line applications.
- A possible improvement would be to import `std::io::Read` or `std::io` explicitly instead of using the fully qualified `std::io::stdin()` path.
