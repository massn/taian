use chrono::{Datelike, NaiveDate};
use inquire::{Select, DateSelect, CustomType};
use taian::calculate_rokuyo;

fn main() {
    println!("Rokuyo Calculator");
    println!();

    // Ask user to choose input method
    let options = vec!["Select date from calendar", "Enter date manually"];
    let choice = Select::new("Choose date input method:", options)
        .prompt()
        .expect("Selection was cancelled");

    let date = if choice == "Select date from calendar" {
        // Calendar format input
        let selected_date = DateSelect::new("Select a date:")
            .prompt()
            .expect("Date selection was cancelled");

        NaiveDate::from_ymd_opt(
            selected_date.year(),
            selected_date.month(),
            selected_date.day()
        ).expect("Please specify a valid date")
    } else {
        // Numeric input
        let year: i32 = CustomType::<i32>::new("Enter year (e.g., 2026):")
            .with_error_message("Please enter a valid year")
            .prompt()
            .expect("Input was cancelled");

        let month: u32 = CustomType::<u32>::new("Enter month (1-12):")
            .with_error_message("Please enter a number between 1 and 12")
            .prompt()
            .expect("Input was cancelled");

        let day: u32 = CustomType::<u32>::new("Enter day (1-31):")
            .with_error_message("Please enter a valid day")
            .prompt()
            .expect("Input was cancelled");

        NaiveDate::from_ymd_opt(year, month, day).expect("Please specify a valid date")
    };

    println!();
    match calculate_rokuyo(date) {
        Some(rokuyo) => {
            println!("Rokuyo for {}/{}/{}: {}",
                     date.year(), date.month(), date.day(), rokuyo);
        }
        None => {
            eprintln!("Failed to calculate Rokuyo for the specified date");
            std::process::exit(1);
        }
    }
}
