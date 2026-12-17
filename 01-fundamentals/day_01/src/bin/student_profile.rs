use std::io;

fn main() {
    const MAX_CGPA: f64 = 4.00;

    let mut name = String::new();
    let mut age = String::new();
    let mut cgpa = String::new();

    println!("Enter your name : ");
    io::stdin().read_line(&mut name).expect("Can't read name.");

    println!("Enter your age : ");
    io::stdin().read_line(&mut age).expect("Can't read age.");

    println!("Enter your cgpa : ");
    io::stdin().read_line(&mut cgpa).expect("Can't read cgpa.");

    let name = name.trim().to_owned();
    let age: u32 = age.trim().parse().expect("Please provide a valid age");
    let cgpa: f64 = cgpa.trim().parse().expect("Please provide a valid cgpa");

    if !(0.0..=MAX_CGPA).contains(&cgpa) {
        println!("Invalid CGPA. It must be between 0.00 to 4.00");
        return;
    }

    println!("\n========== STUDENT PROFILE ==========");
    println!("Name : {}", name);
    println!("Age : {}", age);
    println!("CGPA : {:.2}", cgpa);
    println!("Maximum CGPA : {:.2}", MAX_CGPA);
    println!("Difference : {:.2}", MAX_CGPA - cgpa);
    println!("=====================================");
}
