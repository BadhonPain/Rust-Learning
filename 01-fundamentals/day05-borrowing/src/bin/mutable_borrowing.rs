fn self_interpretation() {
    let mut name = String::from("Badhon");
    let name_borrowed = &mut name;
    // Here, the value is borrowed by name_borrowed; ownership is not transfered.

    // println!("Name : {}", name);
    println!("Name borrowed : {name_borrowed}");

    name_borrowed.push_str("Pain");
    println!("After append suffix : {name_borrowed}");
}

fn append_suffix(text: &mut String) {
    text.push_str(" is Awesome!");
}

fn main() {
    let mut message = String::from("Rust");

    println!("Before: {}", message);

    append_suffix(&mut message);

    println!("After: {}", message);
    println!("=== Self : ===");
    self_interpretation();
}
