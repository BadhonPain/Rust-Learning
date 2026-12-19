fn main() {

    let name = String::from("Badhon");
    let nameAgain = name.clone();  

    println!("name = {name}") 
    // Now no problem cz clone() creates a new independent String
    println!("nameAgain = {nameAgain}")
}