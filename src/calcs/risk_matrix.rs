use std::io;

pub fn risk_matrix() {
    println!("Rate the Likelihood of the threat (1-5):");
    let mut likelihood = String::new();
    io::stdin().read_line(&mut likelihood).expect("Failed to read line");
    let likelihood: u32 = likelihood.trim().parse().expect("Please enter a number");
    println!("Rate the Impact of the threat (1-5):");
    let mut impact = String::new();
    io::stdin().read_line(&mut impact).expect("Failed to read line");
    let impact: u32 = impact.trim().parse().expect("Please enter a number");

    let risk_level = likelihood * impact;
    let risk_category = match risk_level {
        1..=5 => "Low",
        6..=14 => "Medium",
        15..=25 => "High",
        _ => "Unknown",
    };
    println!("");
    println!("Risk Level: {} ({})", risk_level, risk_category);
    println!("");
}