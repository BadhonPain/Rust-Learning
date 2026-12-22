#[derive(Debug)]
struct Student {
    id: u32,
    name: String,
    marks: f64,
}

impl Student {
    fn is_valid(marks: f64) -> bool {
        marks.is_finite() && (0.0..=100.0).contains(&marks)
    }

    fn new(id: u32, name: String, marks: f64) -> Option<Self> {
        if Self::is_valid(marks) {
            Some(Self { id, name, marks })
        } else {
            None
        }
    }

    fn display(&self) {
        println!("=== Student Information ===");
        println!(
            "ID: {}\nName: {}\nMarks: {:.2}\nGrade: {}",
            self.id,
            self.name,
            self.marks,
            self.grade()
        );
    }

    fn has_passed(&self) -> bool {
        self.marks >= 40.0
    }

    fn update_marks(&mut self, change: f64) {
        let updated_marks = self.marks + change;

        if Self::is_valid(updated_marks) {
            self.marks = updated_marks;
        } else {
            println!("Marks must remain between 0 and 100.");
        }
    }

    fn grade(&self) -> &str {
        if self.marks >= 80.0 {
            "A+"
        } else if self.marks >= 70.0 {
            "A"
        } else if self.marks >= 60.0 {
            "A-"
        } else if self.marks >= 50.0 {
            "B"
        } else if self.marks >= 40.0 {
            "C"
        } else {
            "F"
        }
    }
}

fn highest_scorer(students: &[Student]) -> Option<&Student> {
    if students.is_empty() {
        return None;
    }

    let mut max_idx = 0;

    for i in 1..students.len() {
        if students[i].marks > students[max_idx].marks {
            max_idx = i;
        }
    }

    Some(&students[max_idx])
}

fn main() {
    let mut students = vec![
        Student::new(87, String::from("Badhon"), 60.0).unwrap(),
        Student::new(83, String::from("Joya"), 83.0).unwrap(),
        Student::new(71, String::from("Potro"), 75.0).unwrap(),
    ];

    match Student::new(68, String::from("Jude"), -50.0) {
        Some(student) => student.display(),
        None => println!("Invalid student marks. Instance was not created."),
    }

    for student in &students {
        student.display();
        println!("Passed: {}", student.has_passed());
        println!();
    }

    students[0].update_marks(30.0);
    students[1].update_marks(10.0);
    students[2].update_marks(-4.0);

    println!("=== Updated Grades ===");

    for student in &students {
        println!("{}: {}", student.name, student.grade());
    }

    if let Some(student) = highest_scorer(&students) {
        println!(
            "\nHighest scorer: {} with {:.2} marks",
            student.name, student.marks
        );
    }
}
