fn main() {
    let name1 = String::from("Siri");
    let name2 = String::from("Alexa");
    let roll1 = 87;

    let name1_copy = name1;               // ownership moves
    let name2_copy = name2.clone();       // separate & independent String created
    let roll2 = roll1;                    // value of roll1 copied to roll2

    // println!("Name 01 : {name1}"); : Compilation error
    println!("Name 01 copied : {name_copy}");

    println!("Name 02 : {name2}");
    println!("Name 02 copied : {name2_copy}");

    print_name(name2);
    // println!("After passing to print_name() : {name2}"); : Compilation error

    println!("Before passing to print_roll() : {roll1}");
    print_roll(roll1;
    println!("After passing to print_roll() : {roll1}"));
}

fn print_name(name: String) {
    println!("Inside function : {name}");
}

fn print_roll(roll : i32) {
    println!("Inside function : {roll}");
}
