fn process(text: String) {
    println!("Inside: {}", text);
}

fn main() {
    let message = String::from("Ownership");

    // process(message);
    // fix :
    process(message.clone());

    println!("{}",message);
}