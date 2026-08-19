use std::io;

fn main() {
    let mut input = String::new();

    println!("Enter the multiplication table number:");

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let table_number: i32 = input
        .trim()
        .parse()
        .expect("Please enter a valid number");

    println!("________________________________________");
    println!();
    println!("Showing the multiplication table for {}", table_number);
    println!("________________________________________");
    println!();

    for multiplier in 1..=10 {
        println!(
            "{} x {} = {}",
            multiplier,
            table_number,
            multiplier * table_number
        );
    }

    println!("________________________________________");
}
