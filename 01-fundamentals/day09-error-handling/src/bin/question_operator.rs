use std::num::ParseIntError;

fn get_number(input: &str) -> Result<i32, ParseIntError> {
    input.trim().parse::<i32>()
}

fn calculate_square(input: &str) -> Result<i32, ParseIntError> {
    let number = get_number(input)?;

    Ok(number * number)
}

fn main() {
    let inputs = ["10", "25", "hello"];

    for input in inputs {
        match calculate_square(input) {
            Ok(value) => println!("{input} => {value}"),
            Err(error) => println!("{input} => {error}"),
        }
    }

    println!("{:?}", inputs);
}
