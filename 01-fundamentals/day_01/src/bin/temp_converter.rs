// Ex : 02
use std::io;

fn main() {
    let mut cel_temp_str = String::new();
    println!("Enter Temperature in Celsius : ");

    io::stdin()
        .read_line(&mut cel_temp_str)
        .expect("Failed to read input");
    let celsius: f64 = cel_temp_str
        .trim()
        .parse()
        .expect("Please provide a valid integer.");

    let fr_temp = (9 * celsius) / 5 + 32;
    println!("Temperature in Farenheit : {:2}", fr_temp);
}
