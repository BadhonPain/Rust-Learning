fn main() {
    let result: Result<i32, String> = Ok(100);

    let value = result.unwrap();

    println!("Value: {value}");

    let result: Result<i32, String> = Ok(200);

    let value = result.expect("Failed to retrieve value");

    println!("Value: {value}");
}
