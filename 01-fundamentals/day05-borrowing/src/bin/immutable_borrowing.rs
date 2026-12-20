fn self_interpretation() {
    let name = String::from("Badhon");
    let name_borrowed = &name;
    // Here, the value is borrowed by name_borrowed; ownership is not transfered
    println!("Name : {name}");
    println!("Name borrowed : {name_borrowed}");

    /*
       name_borrowed.push_str("Pain");
       Compilation error :
                           1. name is not declared as mutable (mut)
                           2. Also, we couldn't borrowed name mutably,
                              Even if we had wanted to, we couldn't have.
                              because of 1.
    */
}

fn main() {
    let message = String::from("Learning Rust");

    let ref1 = &message;
    let ref2 = &message;

    println!("First reference: {}", ref1);
    println!("Second reference: {}", ref2);

    println!("Original value: {}", message);

    println!("=== Self : ===");
    self_interpretation();
}
