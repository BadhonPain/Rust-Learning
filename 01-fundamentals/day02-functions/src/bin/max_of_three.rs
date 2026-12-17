// Ex 03

fn max_of_three(a: i32, b: i32, c: i32) -> i32 {
    let max_ab = if a > b {a} else {b};
    if max_ab > c {max_ab}
    else {
        c
    }

    // Shorter version :
    // a.max(b).max(c)
}

fn main() {
    println!("{}", max_of_three(10, 20, 30));
    println!("{}", max_of_three(50, 20, 30));
    println!("{}", max_of_three(-10, -20, -5));
    println!("{}", max_of_three(5, 5, 5));
    println!("{}", max_of_three(10, 10, 5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_first_number_is_maximum() {
        assert_eq!(max_of_three(10, 5, 3), 10);
    }

    #[test]
    fn test_second_number_is_maximum() {
        assert_eq!(max_of_three(2, 15, 7), 15);
    }

    #[test]
    fn test_third_number_is_maximum() {
        assert_eq!(max_of_three(4, 8, 20), 20);
    }

    #[test]
    fn test_all_numbers_are_equal() {
        assert_eq!(max_of_three(5, 5, 5), 5);
    }

    #[test]
    fn test_negative_numbers() {
        assert_eq!(max_of_three(-10, -3, -7), -3);
    }
}
