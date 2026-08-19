# Activity Interactive Menu, Functions, and Recursion

This activity is part of my Rust Study Lab and focuses on building an interactive command-line menu using functions, loops, input validation, pattern matching, and recursion.

## Goal

The goal of this exercise is to create a menu-driven program that allows the user to:

1. Add two numbers.
2. Subtract two numbers.
3. Display the multiplication table of a number.
4. Exit the program.

The multiplication table is generated through a recursive function that displays the results from 1 to 10.

## What I practiced

- Creating reusable functions
- Reading user input with `std::io::stdin().read_line()`
- Flushing output with `std::io::Write::flush()`
- Converting user input into `f64` and `i32`
- Validating input with `loop` and `match`
- Performing addition and subtraction operations
- Creating an interactive command-line menu
- Calling functions based on menu choices
- Using recursion to generate a multiplication table
- Defining a stopping condition for recursive calls
- Handling invalid menu options

## Available options

### Option 1 - Add two numbers

The program asks for two numbers and displays their sum.

```text
Result: 10 + 5 = 15
```

### Option 2 - Subtract two numbers

The program asks for two numbers and displays the result of the subtraction.

```text
Result: 10 - 5 = 5
```

### Option 3 - Show a multiplication table

The program asks for a number and recursively displays its multiplication table from 1 to 10.

```text
1 x 2 = 2
2 x 2 = 4
3 x 2 = 6
...
10 x 2 = 20
```

### Option 4 - Exit

The program displays an exit message and terminates without calling the menu again.

## Recursive function

The `show_multiplication_table()` function receives the number and the current multiplier as parameters.

Its execution follows this flow:

1. Check whether the multiplier is greater than 10.
2. Return from the function if the stopping condition is reached.
3. Display the current multiplication result.
4. Call itself with the next multiplier.

This stopping condition is essential because it prevents the recursive function from calling itself indefinitely.

## Input validation

The `read_number()` function keeps asking for input until the user enters a valid number. Invalid values are handled with `match`, and the program displays an error message instead of terminating immediately.

## Program flow

1. The `main()` function calls `run_menu()`.
2. The menu displays the available options.
3. The user selects an option.
4. The corresponding function is executed.
5. After options 1, 2, or 3, the menu is displayed again.
6. Option 4 ends the program.

## How to run

If this exercise is inside a Cargo project, run:

```bash
cargo run
```

If you want to compile it manually, you can use:

```bash
rustc src/main.rs -o 03-functions
./03-functions
```

## Notes

- Variable and function names are written in English for consistency with a professional workflow.
- The program uses `f64` to support decimal values for addition, subtraction, and multiplication tables.
- The recursive multiplication function has a clear base condition at multiplier `10`.
- The menu uses recursive calls to return to the next menu cycle.
- For larger applications, a regular `loop` is generally more suitable for repeatedly displaying a menu because repeated recursive calls can increase stack usage.

## Next step

- Replace recursive calls to `run_menu()` with a main `loop` and use `break` to exit.
- Add multiplication, division, and other arithmetic operations.
- Create separate modules for input, calculations, and menu handling.
- Add automated tests for each mathematical operation.
- Improve the menu layout and output formatting.
