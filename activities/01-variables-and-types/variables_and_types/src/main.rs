fn main() {
    // Calculate age using birth date and current date.

    let name: &str = "Danilo Umbelino";
    let birth_year: u16 = 1987;
    let birth_month: u16 = 7;
    let birth_day: u16 = 31;

    let current_year: u16 = 2026;
    let current_month: u16 = 7;
    let current_day: u16 = 31;

    let mut age: u16 = current_year - birth_year;

    if birth_month > current_month {
        age -= 1;
    } else if birth_month == current_month && birth_day > current_day {
        age -= 1;
    }

    println!("{} is {} years old in {}.", name, age, current_year);
}
