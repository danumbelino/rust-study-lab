use std::io::{self, Write};

fn read_number(prompt: &str) -> f64 {
    loop {
        print!("{}", prompt);
        io::stdout().flush().expect("Failed to flush the output");

        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        match input.trim().parse::<f64>() {
            Ok(number) => return number,
            Err(_) => println!("Invalid input. Please enter a valid number."),
        }
    }
}

fn add_numbers() {
    println!("\n--- Addition ---");

    let first_number = read_number("Enter the first number: ");
    let second_number = read_number("Enter the second number: ");

    let result = first_number + second_number;

    println!("Result: {} + {} = {}", first_number, second_number, result);
}

fn subtract_numbers() {
    println!("\n--- Subtraction ---");

    let first_number = read_number("Enter the first number: ");
    let second_number = read_number("Enter the second number: ");

    let result = first_number - second_number;

    println!("Result: {} - {} = {}", first_number, second_number, result);
}

fn show_multiplication_table(number: f64, multiplier: i32) {
    if multiplier > 10 {
        return;
    }

    println!(
        "{} x {} = {}",
        multiplier,
        number,
        number * multiplier as f64
    );

    show_multiplication_table(number, multiplier + 1);
}

fn multiplication_table() {
    println!("\n--- Multiplication Table ---");

    let number = read_number("Enter a number: ");

    println!("\nMultiplication table for {}:", number);

    show_multiplication_table(number, 1);
}

fn run_menu() {
    println!("\n==============================");
    println!("        INTERACTIVE MENU");
    println!("==============================");
    println!("1 - Add two numbers");
    println!("2 - Subtract two numbers");
    println!("3 - Show a multiplication table");
    println!("4 - Exit");
    println!("==============================");

    let choice = read_number("Choose an option: ") as i32;

    match choice {
        1 => {
            add_numbers();
            run_menu();
        }
        2 => {
            subtract_numbers();
            run_menu();
        }
        3 => {
            multiplication_table();
            run_menu();
        }
        4 => {
            println!("\nExiting the program...");
        }
        _ => {
            println!("\nInvalid option. Please try again.");
            run_menu();
        }
    }
}

fn main() {
    run_menu();
}
