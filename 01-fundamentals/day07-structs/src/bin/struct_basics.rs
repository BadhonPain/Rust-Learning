#[derive(Debug)]

struct Student {
    name: String,
    age: u32,
    department: String,
    cgpa: f64,
}

fn main() {
    let student1 = Student {
        name: String::from("Badhon"),
        age: 26,
        department: String::from("CSE"),
        cgpa: 5.00,
    };

    let student2 = Student {
        name: String::from("Joya"),
        age: 26,
        department: String::from("CSE"),
        cgpa: 5.69,
    };

    let student3 = Student {
        name: String::from("Potro"),
        age: 21,
        department: String::from("CSE"),
        cgpa: 4.69,
    };

    println!("{:#?}", student1);
    println!("{:#?}", student2);
    println!("{:#?}", student3);

    println!("=== All Students CGPA === ");
    println!("{} : {:.2}", student1.name, student1.cgpa);
    println!("{} : {:.2}", student2.name, student2.cgpa);
    println!("{} : {:.2}", student3.name, student3.cgpa);
}
