// ============================================================
// Activity - Static Memory, Stack, Heap, Ownership, and Borrowing
// ============================================================
//
// This example demonstrates:
// - Static memory
// - Stack memory
// - Heap memory
// - Ownership and moves
// - Immutable and mutable borrowing
// - Referencing with &
// - Dereferencing with *
// - String and &str
// - Recursive functions
//
// Run with:
// cargo run
// ============================================================

const APPLICATION_NAME: &str = "Rust Memory Lab";
static VERSION: &str = "1.0.0";

fn stack_example() {
    let number: i32 = 42;
    let active: bool = true;

    println!("\n--- Stack example ---");
    println!("Number stored in a local variable: {}", number);
    println!("Active: {}", active);

    // The & operator creates an immutable reference to number.
    let number_reference: &i32 = &number;

    println!("Reference to number: {:?}", number_reference);

    // The * operator dereferences the reference and accesses the value.
    let number_value: i32 = *number_reference;

    println!("Dereferenced value: {}", number_value);
}

fn heap_example() {
    println!("\n--- Heap and String example ---");

    // String owns its dynamically allocated text data.
    let mut message: String = String::from("Hello");

    println!("Original message: {}", message);

    // Immutable borrowing: the function can read the String,
    // but it does not take ownership of it.
    print_string(&message);

    // Mutable borrowing: the function can modify the String
    // through an exclusive mutable reference.
    append_text(&mut message, " from Rust");

    println!("Updated message: {}", message);

    // A string slice borrows part of the original String.
    // These indexes are safe because the text is ASCII.
    let greeting: &str = &message[0..5];

    println!("String slice: {}", greeting);

    // as_str() creates a &str view of the complete String.
    let complete_message: &str = message.as_str();

    print_str_slice(complete_message);
}

fn print_string(value: &String) {
    println!("Borrowed String: {}", value);
}

fn append_text(value: &mut String, text: &str) {
    // text is borrowed as &str and appended to the owned String.
    value.push_str(text);
}

fn print_str_slice(value: &str) {
    println!("Borrowed string slice: {}", value);
}

fn ownership_example() {
    println!("\n--- Ownership example ---");

    let first_message: String = String::from("Owned String");

    // clone() creates an independent copy of the heap data.
    let second_message: String = first_message.clone();

    println!("First message: {}", first_message);
    println!("Second message: {}", second_message);

    // Ownership is moved into the function.
    let returned_message: String = take_and_return_ownership(first_message);

    println!("Returned message: {}", returned_message);
}

fn take_and_return_ownership(value: String) -> String {
    println!("Function received ownership: {}", value);

    // Ownership is returned to the caller.
    value
}

fn recursive_display(value: &String, index: usize) {
    // Base case: stop when the index reaches the string length.
    if index >= value.chars().count() {
        return;
    }

    // chars() handles Unicode characters more safely than byte indexing.
    if let Some(character) = value.chars().nth(index) {
        println!("Character {}: {}", index, character);
    }

    // Recursive call with the next character index.
    recursive_display(value, index + 1);
}

fn recursion_example() {
    println!("\n--- Recursion and borrowing example ---");

    let text: String = String::from("Rust");

    // The String is borrowed, so ownership remains with text.
    recursive_display(&text, 0);

    println!("The owner can still use the text: {}", text);
}

fn immutable_borrowing_example() {
    println!("\n--- Immutable borrowing example ---");

    let language: String = String::from("Rust");

    // Multiple immutable references are allowed at the same time.
    let reference_one: &String = &language;
    let reference_two: &String = &language;

    println!("Reference one: {}", reference_one);
    println!("Reference two: {}", reference_two);
}

fn mutable_borrowing_example() {
    println!("\n--- Mutable borrowing example ---");

    let mut language: String = String::from("Rust");

    {
        // Only one mutable reference is active in this scope.
        let mutable_reference: &mut String = &mut language;

        mutable_reference.push_str(" programming");
        println!("Modified through mutable reference: {}", mutable_reference);
    }

    // The mutable borrow ended at the end of the block.
    println!("Original owner after borrowing: {}", language);
}

fn main() {
    println!("Application: {}", APPLICATION_NAME);
    println!("Version: {}", VERSION);

    stack_example();
    heap_example();
    ownership_example();
    recursion_example();
    immutable_borrowing_example();
    mutable_borrowing_example();

    println!("\nProgram finished.");
}
