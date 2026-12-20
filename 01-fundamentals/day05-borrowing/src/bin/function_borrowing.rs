fn get_length(text: &str) -> usize {
    text.len()
}

fn append_suffix(text: &mut String) {
    text.push_str(" Programming");
}

fn main() {
    let mut language = String::from("Rust");

    // Immutable borrowing
    let length = get_length(&language);

    println!("Initial length: {}", length);
    println!("Original: {}", language);

    // Mutable borrowing
    append_suffix(&mut language);

    println!("Modified: {}", language);
}
