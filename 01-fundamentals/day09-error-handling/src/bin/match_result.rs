fn safe_divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("Can't divide by zero."));
    }
    Ok(a / b)
}

fn main() {
    let a = 5;
    let b = 0;

    match safe_divide(a, b) {
        Ok(result) => println!("Result : {}", result),
        Err(msg) => println!("{msg}"),
    }
}
