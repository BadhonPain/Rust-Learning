// Ex 02

fn factorial(n: u32) -> u32 {
    if n == 0 || n == 1 {
        1
    } else {
        n * factorial(n - 1)
    }
}

fn main() {
    println!("Factorial: {}", factorial(5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_factorial_of_zero() {
        assert_eq!(factorial(0), 1);
    }

    #[test]
    fn test_factorial_of_one() {
        assert_eq!(factorial(1), 1);
    }

    #[test]
    fn test_factorial_of_five() {
        assert_eq!(factorial(5), 120);
    }

    #[test]
    fn test_factorial_of_ten() {
        assert_eq!(factorial(10), 3628800);
    }
}
