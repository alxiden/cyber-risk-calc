use std::io;

use crate::calcs::ale_calc::ale_calculator;

// Value of Safeguard (So) = ALEbefore - ALEafter - Annual Cost of Safeguard (CoS)


pub fn calculate_so_risk() {
    let ale_before = {
        println!("Calculating ALE before safeguard:");
        ale_calculator()
    };
    let ale_after = {
        println!("Calculating ALE after safeguard:");
        ale_calculator()
    };
    println!("Please enter the Annual Cost of Safeguard (CoS):");
    let mut cos = String::new();
    io::stdin().read_line(&mut cos).expect("Failed to read line");
    let cos: f64 = cos.trim().parse().expect("Invalid input");

    let so = ale_before - ale_after - cos;
    println!("");
    println!("Value of Safeguard (So): {}", so);
    println!("=====================");
    println!("");
}