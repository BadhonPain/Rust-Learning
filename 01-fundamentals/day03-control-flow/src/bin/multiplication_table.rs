// Ex 01
use std::io;

fn print_multiplication_table(num: i32) {
    for i in 1..=10 {
        println!("{num} x {i} = {}", num * i);
    }
}

fn main() {
    let mut num = String::new();
    println!("Enter a number : ");

    io::stdin().read_line(& mut num).expect("Can't read the number.");
    let num: i32 = num.trim().parse().expect("Please provide a valid number.");
    print_multiplication_table(num);
}

// Test
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multiplication_table_calculation() {
        assert_eq!(5 * 1, 5);
        assert_eq!(5 * 5, 25);
        assert_eq!(5 * 10, 50);
    }

    #[test]
    fn test_negative_number() {
        assert_eq!(-3 * 5, -15);
    }
}