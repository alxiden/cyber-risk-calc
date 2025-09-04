fn get_rating(prompt: &str) -> u32 {
    use std::io;
    loop {
        println!("");
        println!("{}", prompt);
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        match input.trim().parse::<u32>() {
            Ok(num) if num >= 1 && num <= 5 => return num,
            _ => println!("Please enter a number between 1 and 5."),
        }
    }
}

pub fn risk_matrix() {
    let likelihood = get_rating("Rate the Likelihood of the threat (1-5):");
    let impact = get_rating("Rate the Impact of the threat (1-5):");

    let risk_level = likelihood * impact;
    let risk_category = match risk_level {
        1..=5 => "Low",
        6..=14 => "Medium",
        15..=25 => "High",
        _ => "Unknown",
    };
    println!("\nRisk Level: {} ({})", risk_level, risk_category);
    println!("=====================\n");
}