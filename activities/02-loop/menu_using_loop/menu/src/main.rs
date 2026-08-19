fn main() {
    loop {
        println!("");
        println!("Please enter a number:");
        println!(
            r#"
            1 
            2
            3 to exit
        "#
        );
        let mut input = String::new();
        std::io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        let choice: i32 = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Invalid input. Please enter a number.");
                continue;
            }
        };

        match choice {
            1 => println!("\n1 - You selected option 1\n"),
            2 => println!("\n2 - You selected option 2\n"),
            3 => {
                println!("\n3 - Exiting...\n");
                break;
            }
            _ => println!("Invalid option. Please try again.\n"),
        }
    }
}
