// Ex : 03
use std::io;

fn main() {
    let mut num_1 = String::new();
    let mut num_2 = String::new();

    println!("Enter two numbers : ");

    io::stdin()
        .read_line(&mut num_1)
        .expect("Can't read input.");
    io::stdin()
        .read_line(&mut num_2)
        .expect("Can't read input.");

    let number1: f64 = num_1
        .trim()
        .parse()
        .expect("Please provide a valid number.");
    let number2: f64 = num_2
        .trim()
        .parse()
        .expect("Please provide a valid number.");

    println!("Sum : {}", number1 + number2);
    println!("Subtraction : {}", number1 - number2);
    println!("Product : {}", number1 * number2);
    if number2 != 0.0 {
        println!("Quotient : {}", number1 / number2);
    } else {
        println!("Can't divide by zero");
    }
}
