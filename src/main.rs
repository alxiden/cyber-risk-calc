mod calcs;
use calcs::ale_calc::*;
use calcs::sle_calc::*;
use calcs::so_calc::*;
use calcs::risk_matrix::*;
use std::io;

// Single Loss Expectancy (SLE) = Asset Value (AV) x Exposure Factor (EF)

// Annualized Loss Expectancy (ALE) = SLE x Annual Rate of Occurrence (ARO)

// Value of Safeguard (So) = ALEbefore - ALEafter - Annual Cost of Safeguard (CoS)

fn display_help() {
    println!("");
    println!("This application helps calculate cyber risk metrics:");
    println!("");
    println!("1. Single Loss Expectancy (SLE): Calculates potential loss from a single incident.");
    println!("For this, you will need to provide:");
    println!("   - Asset Value (AV): The monetary value of the asset.");
    println!("   - Exposure Factor (EF): The percentage of asset loss due to a threat (as a decimal 1.0 being complete loss and 0.0 being no loss).");
    println!("");
    println!("2. Annualized Loss Expectancy (ALE): Estimates yearly loss based on SLE and occurrence rate.");
    println!("For this, you will need to provide:");
    println!("   - Single Loss Expectancy (SLE): This calculation is a part of the function.");
    println!("   - Annual Rate of Occurrence (ARO): How often you expect the threat to occur annually.");
    println!("");
    println!("3. Value of Safeguard (So): Evaluates the effectiveness of a security measure.");
    println!("For this, you will need to provide:");
    println!("   - ALE before safeguard: The ALE calculated without the safeguard in place. This calculation is a part of the function.");
    println!("   - ALE after safeguard: The ALE calculated with the safeguard in place. This calculation is a part of the function.");
    println!("   - Annual Cost of Safeguard (CoS): The yearly cost to implement and maintain the safeguard.");
    println!("Follow the prompts to input necessary values for calculations.");
    println!("");
}


fn menu() {
    println!("1. Calculate Single Loss Expectancy (SLE)");
    println!("2. Calculate Annualized Loss Expectancy (ALE)");
    println!("3. Calculate Value of Safeguard (So)");
    println!("4. Calculate Risk Matrix");
    println!("5. Help");
    println!("6. Exit");
    let mut option = String::new();
    io::stdin().read_line(&mut option).expect("Failed to read line");
     match option.trim() {
        "1" => { sle_calculator(); },
        "2" => { ale_calculator(); },
        "3" => { calculate_so_risk(); },
        "4" => { risk_matrix(); },
        "5" => { display_help(); },
        "6" => std::process::exit(0),
        _ => println!("Invalid option"),
    }
}


fn main() {
    println!("");
    println!("Cyber Risk Calculator");
    println!("=====================");
    println!("");
    loop {
        menu();
    }
}
