use std::io::{self, Write};

fn read_celsius() -> f64 {
    loop {
        println!("Enter temperature in Celsius: ");
        io::stdout().flush().expect("Could not display prompt");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Could not red input");

        match input.trim().parse::<f64>() {
            Ok(celsius) if celsius.is_finite() && celsius >= -273.15 => {
                return celsius;
            }
            Ok(_) => {
                println!("Enter a finite temperature of -273.15 C or higher.");
            }
            Err(_) => {
                println!("Please enter a valid number, such as 25 or 25.5.");
            }
        }
    }
}

fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}
fn main() {
    let celsius = read_celsius();
    let fahrenheit = celsius_to_fahrenheit(celsius);

    println!("{:.1}C = {:.}F", celsius, fahrenheit);

    /*
    let scores = [35, 55, 82];

    for score in scores {
        let value = if score >= 50 { "Pass" } else { "Try again" };

        println!("Final value : {}", value);
    }

    for i in 1..=10 {
        if i == 3 {
            continue;
        }
    }

    let mut count = 5;
    while count >= 1 {
        println!("{}", count);
        count -= 1;
    }
    */
}
