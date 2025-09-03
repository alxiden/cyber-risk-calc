// Ensure the modules exist: src/calcs/mod.rs, src/calcs/ale_calc.rs, src/calcs/sle_calc.rs, src/calcs/so_calc.rs
mod calcs;
use calcs::ale_calc::*;
use calcs::sle_calc::*;
use calcs::so_calc::*;
use std::io;

// Single Loss Expectancy (SLE) = Asset Value (AV) x Exposure Factor (EF)

// Annualized Loss Expectancy (ALE) = SLE x Annual Rate of Occurrence (ARO)

// Value of Safeguard (So) = ALEbefore - ALEafter - Annual Cost of Safeguard (CoS)


fn menu() {
    println!("1. Calculate Single Loss Expectancy (SLE)");
    println!("2. Calculate Annualized Loss Expectancy (ALE)");
    println!("3. Calculate Value of Safeguard (So)");
    println!("4. Exit");
    let mut option = String::new();
    io::stdin().read_line(&mut option).expect("Failed to read line");
     match option.trim() {
        "1" => { sle_calculator(); },
        "2" => { ale_calculator(); },
        "3" => { calculate_so_risk(); },
        "4" => std::process::exit(0),
        _ => println!("Invalid option"),
    }
}


fn main() {
    menu();
}
