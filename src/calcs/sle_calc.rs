use std::io;

// Single Loss Expectancy (SLE) = Asset Value (AV) x Exposure Factor (EF)

pub fn sle_calculator() -> f64 {
    println!("Please enter the Asset Value:");
    let mut asset_value = String::new();
    io::stdin().read_line(&mut asset_value).expect("Failed to read line");
    let asset_value: f64 = asset_value.trim().parse().expect("Invalid input");

    println!("Please enter the Exposure Factor (as a decimal):");
    let mut exposure_factor = String::new();
    io::stdin().read_line(&mut exposure_factor).expect("Failed to read line");
    let exposure_factor: f64 = exposure_factor.trim().parse().expect("Invalid input");

    let sle = asset_value * exposure_factor;
    println!("");
    println!("Single Loss Expectancy (SLE): {}", sle);
    println!("=====================");
    println!("");
    sle
}