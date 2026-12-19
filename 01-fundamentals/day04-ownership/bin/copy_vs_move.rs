fn main() {
    let a = 10;
    let b = a; // copy cz i32 type implements Copy trait

    println!("a = {}", a);
    println!("b = {}", b);

    let name = String::from("Badhon");
    let nameAgain = name;  // move cz String type doesn't implement Copy trait

    println!("name = {name}") // compilation error
    println!("nameAgain = {nameAgain}")
}