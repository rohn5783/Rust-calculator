use std::io;

fn main() {
    println!("🔥 Unlimited CLI Calculator");
    println!("Type 'exit' anytime to quit.\n");

    // First number
    let mut current_result = take_number("Enter first number:");

    loop {
        // Operator
        println!("\nEnter operator (+, -, *, /):");

        let mut op = String::new();
        io::stdin().read_line(&mut op).unwrap();
        let op = op.trim();

        if op == "exit" {
            println!("Calculator closed ✅");
            break;
        }

        if !["+", "-", "*", "/"].contains(&op) {
            println!("❌ Invalid operator! Try again.");
            continue;
        }

        // Next number
        let next_number = take_number("Enter next number:");

        // Divide by zero protection
        if op == "/" && next_number == 0 {
            println!("❌ Cannot divide by zero!");
            continue;
        }

        // Calculation
        current_result = match op {
            "+" => current_result + next_number,
            "-" => current_result - next_number,
            "*" => current_result * next_number,
            "/" => current_result / next_number,
            _ => current_result,
        };

        println!("✅ Current Result = {}", current_result);
    }
}

// Function to safely take numbers
fn take_number(message: &str) -> i32 {
    loop {
        println!("{}", message);

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let input = input.trim();

        if input == "exit" {
            println!("Calculator closed ✅");
            std::process::exit(0);
        }
        // println!("✅ Current Result = {}", &input);

        match input.parse::<i32>() {
            Ok(num) => return num,
            Err(_) => {
                println!("❌ Invalid number, please try again.");
                continue;
            }
        }
    }
}
