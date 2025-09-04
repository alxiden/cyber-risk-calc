use std::io;


use crate::calcs::sle_calc::sle_calculator;

// Annualized Loss Expectancy (ALE) = SLE x Annual Rate of Occurrence (ARO)

pub fn ale_calculator() -> f64 {
    let sle = sle_calculator();
    println!("Please enter the Annual Rate of Occurrence (ARO):");
    let mut aro = String::new();
    io::stdin().read_line(&mut aro).expect("Failed to read line");
    let aro: f64 = aro.trim().parse().expect("Invalid input");

    let ale = sle * aro;
    println!("");
    println!("Annualized Loss Expectancy (ALE): {}", ale);
    println!("=====================");
    println!("");
    ale
}