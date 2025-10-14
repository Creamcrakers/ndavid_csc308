use std::io;

/// Converts Celsius to Fahrenheit
fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    (celsius * 9.0 / 5.0) + 32.0
}

/// Converts Fahrenheit to Celsius
fn fahrenheit_to_celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

fn main() {
    println!("=== NMA Weather Temperature Converter ===");
    println!("Choose conversion type:");
    println!("1. Celsius → Fahrenheit");
    println!("2. Fahrenheit → Celsius");

    let mut choice = String::new();
    io::stdin()
        .read_line(&mut choice)
        .expect("Failed to read input");

    let choice = choice.trim();

    let mut temp_input = String::new();
    println!("Enter the temperature value:");
    io::stdin()
        .read_line(&mut temp_input)
        .expect("Failed to read temperature");

    let temp_value: f64 = match temp_input.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("❌ Invalid number entered.");
            return;
        }
    };

    match choice {
        "1" => {
            let result = celsius_to_fahrenheit(temp_value);
            println!("{:.2}°C = {:.2}°F", temp_value, result);
        }
        "2" => {
            let result = fahrenheit_to_celsius(temp_value);
            println!("{:.2}°F = {:.2}°C", temp_value, result);
        }
        _ => println!("❌ Invalid selection. Please choose 1 or 2."),
    }
}
