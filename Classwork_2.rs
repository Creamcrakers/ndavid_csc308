use std::io;

fn main() {
    println!("=== Smart Café Discount Calculator ===");

    // Prompt the user for the original bill amount
    println!("Enter your total bill amount (₦):");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    // Convert input to a number
    let bill: f64 = match input.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("❌ Please enter a valid number.");
            return;
        }
    };

    // Determine discount rate
    let discount_rate = if bill > 10_000.0 {
        0.15
    } else if bill > 5_000.0 {
        0.10
    } else {
        0.0
    };

    // Calculate discount and final bill
    let discount_amount = bill * discount_rate;
    let final_bill = bill - discount_amount;

    // Display results
    println!("\nOriginal Bill: ₦{:.2}", bill);
    println!("Discount Applied: {:.0}%", discount_rate * 100.0);
    println!("Final Bill: ₦{:.2}", final_bill);
}
