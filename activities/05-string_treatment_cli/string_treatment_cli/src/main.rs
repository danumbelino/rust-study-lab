use std::io::{self, Write};

fn main() {
    loop {
        print_menu();

        let option = read_input("Choose an option: ");

        match option.as_str() {
            "1" => string_indices_example(),
            "2" => credit_card_example(),
            "3" => cpf_example(),
            "4" => cnpj_example(),
            "5" => federative_unit_example(),
            "6" => {
                println!("\nExiting the application...");
                break;
            }
            _ => println!("\nInvalid option. Please try again."),
        }
    }
}

fn print_menu() {
    println!("\n========================================");
    println!("       STRING TREATMENT LAB");
    println!("========================================");
    println!("1 - Work with string indices");
    println!("2 - Format a credit card number");
    println!("3 - Format a Brazil CPF");
    println!("4 - Format a Brazil CNPJ");
    println!("5 - Find a Brazilian federative unit");
    println!("6 - Exit");
    println!("========================================");
}

fn read_input(prompt: &str) -> String {
    loop {
        print!("{}", prompt);
        io::stdout().flush().expect("Failed to flush output");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        let input = input.trim().to_string();

        if !input.is_empty() {
            return input;
        }

        println!("Input cannot be empty.");
    }
}

fn digits_only(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_digit())
        .collect()
}

fn string_indices_example() {
    println!("\n--- String indices and slices ---");

    let text = read_input("Enter a word or phrase using ASCII characters: ");

    println!("Text: {}", text);
    println!("Byte length: {}", text.len());

    if text.is_char_boundary(0) {
        println!("Index 0 is a valid UTF-8 character boundary.");
    }

    let first_part: &str = text.get(..text.len().min(5)).unwrap_or("");
    println!("First five bytes, or fewer: {}", first_part);

    println!("Characters and their byte positions:");
    for (byte_index, character) in text.char_indices() {
        println!("Byte index {} contains '{}'", byte_index, character);
    }

    println!("\nImportant: String ranges use byte indices, not character positions.");
    println!("Using get() avoids panicking when the requested range is invalid.");
}

fn credit_card_example() {
    println!("\n--- Credit card formatting ---");

    let input = read_input("Enter a card number: ");
    let digits = digits_only(&input);

    if digits.len() != 16 {
        println!("Please enter exactly 16 digits for this example.");
        return;
    }

    let masked = format!("**** **** **** {}", &digits[12..16]);

    println!("Formatted card: {}", format_groups(&digits, 4));
    println!("Masked card: {}", masked);
    println!("Never log or expose complete payment card numbers in production.");
}

fn cpf_example() {
    println!("\n--- Brazil CPF formatting ---");

    let input = read_input("Enter an 11-digit CPF: ");
    let digits = digits_only(&input);

    if digits.len() != 11 {
        println!("A CPF must contain exactly 11 digits.");
        return;
    }

    let formatted = format!(
        "{}.{}.{}-{}",
        &digits[0..3],
        &digits[3..6],
        &digits[6..9],
        &digits[9..11]
    );

    println!("Formatted CPF: {}", formatted);
    println!("This example formats the value but does not validate CPF check digits.");
}

fn cnpj_example() {
    println!("\n--- Brazil CNPJ formatting ---");

    let input = read_input("Enter a 14-digit CNPJ: ");
    let digits = digits_only(&input);

    if digits.len() != 14 {
        println!("A numeric CNPJ must contain exactly 14 digits.");
        return;
    }

    let formatted = format!(
        "{}.{}.{}/{}-{}",
        &digits[0..2],
        &digits[2..5],
        &digits[5..8],
        &digits[8..12],
        &digits[12..14]
    );

    println!("Formatted CNPJ: {}", formatted);
    println!("This example formats the value but does not validate CNPJ check digits.");
}

fn federative_unit_example() {
    println!("\n--- Brazilian federative units ---");

    let input = read_input("Enter a UF abbreviation or state name: ");
    let normalized = input.to_uppercase();

    let units = [
        ("AC", "Acre"),
        ("AL", "Alagoas"),
        ("AP", "Amapá"),
        ("AM", "Amazonas"),
        ("BA", "Bahia"),
        ("CE", "Ceará"),
        ("DF", "Distrito Federal"),
        ("ES", "Espírito Santo"),
        ("GO", "Goiás"),
        ("MA", "Maranhão"),
        ("MT", "Mato Grosso"),
        ("MS", "Mato Grosso do Sul"),
        ("MG", "Minas Gerais"),
        ("PA", "Pará"),
        ("PB", "Paraíba"),
        ("PR", "Paraná"),
        ("PE", "Pernambuco"),
        ("PI", "Piauí"),
        ("RJ", "Rio de Janeiro"),
        ("RN", "Rio Grande do Norte"),
        ("RS", "Rio Grande do Sul"),
        ("RO", "Rondônia"),
        ("RR", "Roraima"),
        ("SC", "Santa Catarina"),
        ("SP", "São Paulo"),
        ("SE", "Sergipe"),
        ("TO", "Tocantins"),
    ];

    match units
        .iter()
        .find(|(uf, name)| normalized == *uf || normalized == name.to_uppercase())
    {
        Some((uf, name)) => println!("Found: {} - {}", uf, name),
        None => println!("Federative unit not found."),
    }
}

fn format_groups(value: &str, group_size: usize) -> String {
    value
        .as_bytes()
        .chunks(group_size)
        .map(|group| std::str::from_utf8(group).unwrap_or(""))
        .collect::<Vec<&str>>()
        .join(" ")
}
