use std::io;

fn main() {
    println!("=== EKEDC Smart Meter Billing Calculator ===");

    // Prompt for electricity usage in kWh
    println!("Enter electricity usage (in kWh):");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let usage: f64 = match input.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("❌ Invalid number entered.");
            return;
        }
    };

    // Determine rate per kWh
    let rate = if usage > 200.0 {
        30.0
    } else if usage > 100.0 {
        25.0
    } else {
        20.0
    };

    // Calculate total bill
    let total_bill = usage * rate;

    // Display the result
    println!("\nElectricity Usage: {:.2} kWh", usage);
    println!("Rate Applied: ₦{:.2} per kWh", rate);
    println!("Total Electricity Bill: ₦{:.2}", total_bill);
}
