fn get_marks() -> Result<u32, String> {
    Ok(85)
}

fn check() -> Result<u32, String> {
    Err(String::from("Invalid marks"))
}

fn main() {
    println!("{:?}", get_marks());
    println!("{:?}", check());
}
