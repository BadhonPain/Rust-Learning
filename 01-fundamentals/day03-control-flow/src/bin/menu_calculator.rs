// Ex 03
use std::io;

fn addition(num1: f64, num2: f64) -> f64 {
    num1 + num2
}
fn subtraction(num1: f64, num2: f64) -> f64 {
    num1 - num2
}
fn multiplication(num1: f64, num2: f64) -> f64 {
    num1 * num2
}
fn division(num1: f64, num2: f64) -> f64 {
    if num2 == 0.0 {
        0.0
    } else {
        num1 / num2
    }
}
fn print_commands() {
    println!("1. Addition");
    println!("2. Subtraction");
    println!("3. Multiplication");
    println!("4. Division");
    println!("5. Exit");
}

fn main() {
    loop {
        let mut num1 = String::new();
        let mut num2 = String::new();
        let mut operation = String::new();

        println!("==================== Available Operations ====================");
        print_commands();
        println!("==============================================================");

        println!("Enter operation name (e.g. Addition or Exit):");
        io::stdin()
            .read_line(&mut operation)
            .expect("Can't read the operation.");
        let operation = operation.trim().to_owned();

        if operation == "Exit" {
            println!("Thanks for your time 💕");
            break;
        }

        if operation != "Addition"
            && operation != "Subtraction"
            && operation != "Multiplication"
            && operation != "Division"
        {
            println!("Invalid Operation. Please choose a valid operation.");
            continue;
        }

        println!("\nEnter two numbers(one per line): ");
        io::stdin()
            .read_line(&mut num1)
            .expect("Can't read the input.");
        io::stdin()
            .read_line(&mut num2)
            .expect("Can't read the input.");

        let num1: f64 = num1.trim().parse().expect("Please provide a valid number.");
        let num2: f64 = num2.trim().parse().expect("Please provide a valid number.");

        match operation.as_str() {
            "Addition" => println!("{:.2}", addition(num1, num2)),
            "Subtraction" => println!("{:.2}", subtraction(num1, num2)),
            "Multiplication" => println!("{:.2}", multiplication(num1, num2)),
            "Division" => {
                let result: f64 = division(num1, num2);
                if num1 != 0.0 && result == 0.0 {
                    println!("Can't divide by zero.");
                } else {
                    println!("{:.2}", result);
                }
            }
            _ => {}
        }
    }
}

// Test
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_addition() {
        assert_eq!(addition(5.0, 3.0), 8.0);
    }

    #[test]
    fn test_subtraction() {
        assert_eq!(subtraction(5.0, 3.0), 2.0);
    }

    #[test]
    fn test_multiplication() {
        assert_eq!(multiplication(5.0, 3.0), 15.0);
    }

    #[test]
    fn test_division() {
        assert_eq!(division(10.0, 2.0), 5.0);
    }
}
