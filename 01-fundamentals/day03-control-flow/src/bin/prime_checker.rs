// Ex 02
use std::io;

fn prime_checker(num: i32) -> bool {
    if num < 2 {
        return false;
    }

    let mut j = 2;
    for i in 2..=num / j {
        if num % i == 0 {
            return false;
        }
        j += 1;
    }
    true
}

fn main() {
    let mut num = String::new();
    io::stdin()
        .read_line(&mut num)
        .expect("Can't read the input.");
    let num: i32 = num.trim().parse().expect("Please provide a valid number.");

    if prime_checker(num) {
        println!("Prime");
    } else {
        println!("Not Prime");
    }
}

// Test
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prime_numbers() {
        assert!(prime_checker(2));
        assert!(prime_checker(7));
        assert!(prime_checker(13));
    }

    #[test]
    fn test_non_prime_numbers() {
        assert!(!prime_checker(1));
        assert!(!prime_checker(0));
        assert!(!prime_checker(-5));
        assert!(!prime_checker(10));
    }
}
