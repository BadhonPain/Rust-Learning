use std::io;
use std::num::ParseFloatError;
use std::num::ParseIntError;

struct Student {
    name: String,
    age: u32,
    cgpa: f64,
}

fn validate_age(age_input: &str) -> Result<u32, ParseIntError> {
    let age = age_input.trim().parse::<u32>()?;
    Ok(age)
}

fn validate_cgpa(cgpa_input: &str) -> Result<f64, ParseFloatError> {
    let cgpa = cgpa_input.trim().parse::<f64>()?;
    Ok(cgpa)
}

fn register_student(name: &str, age_input: &str, cgpa_input: &str) -> Result<Student, String> {
    let name = name.trim();

    if name.is_empty() {
        return Err(String::from("Name error."));
    }

    let name = name.split_whitespace().collect::<Vec<&str>>().join(" ");

    let age = validate_age(age_input).map_err(|_| String::from("Age parsing error."))?;

    if age < 18 {
        return Err(String::from("Age error."));
    }

    let cgpa = validate_cgpa(cgpa_input).map_err(|_| String::from("CGPA parsing error."))?;

    if !(0.0..4.0).contains(&cgpa) {
        // this rejects NaN, simple boundary check accepts
        return Err(String::from("CGPA range error."));
    }

    Ok(Student { name, age, cgpa })
}

fn main() {
    let mut name_input = String::new();
    let mut age_input = String::new();
    let mut cgpa_input = String::new();

    println!(
        "Welcome to Student Registration System. Fill up the fields to complete your registration."
    );

    println!("Enter Name : ");
    io::stdin()
        .read_line(&mut name_input)
        .expect("Can't read name");

    println!("Enter Age : ");
    io::stdin()
        .read_line(&mut age_input)
        .expect("Can't read age");

    println!("Enter CGPA : ");
    io::stdin()
        .read_line(&mut cgpa_input)
        .expect("Can't read cgpa");

    match register_student(&name_input, &age_input, &cgpa_input) {
        Ok(Student { name, age, cgpa }) => println!(
            "\nStudent Successfully Registered !\n=== Info ===\nName : {name}\nAge : {age}\nCGPA : {:.2}",
            cgpa
        ),
        Err(error) => println!("\nRegistration failed : {}", error),
    }
}
