fn increase_marks(marks: &mut i32, amount: i32) {
    *marks += amount;
}

fn has_passed(marks: &i32) -> bool {
    *marks >= 40
}

fn display_marks(marks: &i32) {
    println!("Final Marks: {}", marks);
}

fn main() {
    let mut marks1 = 35;

    increase_marks(&mut marks1, 5);
    display_marks(&marks1);

    println!("Has passed: {}", has_passed(&marks1));

    let mut marks2 = 60;

    increase_marks(&mut marks2, 10);
    display_marks(&marks2);

    println!("Has passed: {}", has_passed(&marks2));

    let mut marks3 = 25;

    increase_marks(&mut marks3, 5);
    display_marks(&marks3);

    println!("Has passed: {}", has_passed(&marks3));

    println!(
        "All values are still usable: {} {} {}",
        marks1, marks2, marks3
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_increase_marks() {
        let mut marks = 35;

        increase_marks(&mut marks, 5);

        assert_eq!(marks, 40);
    }

    #[test]
    fn test_has_passed() {
        assert_eq!(has_passed(&40), true);
        assert_eq!(has_passed(&30), false);
    }

    #[test]
    fn test_display_marks_does_not_change_value() {
        let marks = 75;

        display_marks(&marks);

        assert_eq!(marks, 75);
    }
}
