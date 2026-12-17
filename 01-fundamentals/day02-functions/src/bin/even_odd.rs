// Ex 01
fn is_even(number: i32) -> bool {
    if number % 2 == 0 {
        true
    } else {
        false
    }
    // Shorter version : number % 2 == 0
}

fn main() {
    println!("{}", is_even(10));
    println!("{}", is_even(7));
    println!("{}", is_even(0));
    println!("{}", is_even(-4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_even() {
        assert_eq!(is_even(4), true);
        assert_eq!(is_even(7), false);
        assert_eq!(is_even(0), true);
    }
}