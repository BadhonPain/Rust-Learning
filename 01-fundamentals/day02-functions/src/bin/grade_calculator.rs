// Mini Project : Grade Calculator
use std::io;

fn calculate_average(a: f64, b: f64, c: f64) -> f64 {
    (a + b + c) / 3.0
}

fn get_grade(average: f64) -> char {
    if average >= 80.0 {
        'A'
    } else if average >= 70.0 {
        'B'
    } else if average >= 60.0 {
        'C'
    } else if average >= 50.0 {
        'D'
    } else {
        'F'
    }
}

fn is_passed(average: f64) -> bool {
    average >= 50.0
}

fn main() {
    let mut mark1 = String::new();
    let mut mark2 = String::new();
    let mut mark3 = String::new();

    println!("Enter three marks(one per line) : ");
    io::stdin()
        .read_line(&mut mark1)
        .expect("Can't read mark 1");
    io::stdin()
        .read_line(&mut mark2)
        .expect("Can't read mark 2");
    io::stdin()
        .read_line(&mut mark3)
        .expect("Can't read mark 3");

    let mark1: f64 = mark1.trim().parse().expect("Please provide a valid mark.");
    let mark2: f64 = mark2.trim().parse().expect("Please provide a valid mark.");
    let mark3: f64 = mark3.trim().parse().expect("Please provide a valid mark.");

    let average = calculate_average(mark1, mark2, mark3);
    println!("\nMarks : {}, {}, {}", mark1, mark2, mark3);
    println!("Average : {:.2}", average);
    println!("Grade : {}", get_grade(average));
    println!("Passed : {}", is_passed(average));
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grade_a_plus() {
        assert_eq!(get_grade(85.0), 'A');
    }

    #[test]
    fn test_grade_b() {
        assert_eq!(get_grade(75.0), 'B');
    }

    #[test]
    fn test_grade_c() {
        assert_eq!(get_grade(65.0), 'C');
    }

    #[test]
    fn test_grade_d() {
        assert_eq!(get_grade(55.0), 'D');
    }

    #[test]
    fn test_grade_fail() {
        assert_eq!(get_grade(40.0), 'F');
    }

    #[test]
    fn test_grade_boundaries() {
        assert_eq!(get_grade(80.0), 'A');
        assert_eq!(get_grade(70.0), 'B');
        assert_eq!(get_grade(60.0), 'C');
        assert_eq!(get_grade(50.0), 'D');
    }
}
