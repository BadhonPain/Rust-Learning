fn main() {
    let name = String::from("Badhon");

    {
        let message = String::from("Hello Rust");
        println!("{message}");
    }

    // println!("{message}"); // Compilation error : out of scope
    println!("Before passing to drop() : {name}");
    drop(name);
    // println!("After passing to drop : {name}");
    // This will create a compilation error : same as function ownership, here just drop() is used as function
}
