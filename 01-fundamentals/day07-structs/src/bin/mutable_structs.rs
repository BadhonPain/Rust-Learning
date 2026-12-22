#[derive(Debug)]

struct Employee {
    name: String,
    salary: f64,
    experience: u32,
}

fn main() {
    let mut employee = Employee {
        name: String::from("Badhon"),
        salary: 20000.85,
        experience: 4,
    };

    println!("Before update : {:#?}", employee);

    employee.salary = 25000.673;
    employee.experience = 5;

    println!("After update : {:#?}", employee);
}
