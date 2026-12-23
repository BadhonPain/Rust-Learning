#[derive(Debug, PartialEq)]

enum EnrollmentStatus {
    Enrolled,
    Completed,
    Suspended(String),
    DroppedOut,
}

struct Course {
    code: String,
    title: String,
    credit: u32,
}

struct Student {
    id: u32,
    name: String,
    enroll_status: EnrollmentStatus,
    courses: Vec<Course>,
}

impl Student {
    fn new(id: u32, name: String, enroll_status: EnrollmentStatus, courses: Vec<Course>) -> Self {
        Self {
            id,
            name,
            enroll_status,
            courses,
        }
    }

    fn enroll_course(&mut self, course: Course) {
        self.courses.push(course);
    }

    fn display(&self) {
        println!("=== Student Information ===");
        println!("Name : {}\nID : {}", self.name, self.id);
        match &self.enroll_status {
            EnrollmentStatus::Enrolled => {
                println!("Enrollment Status : Enrolled");
                println!("Enrolled Courses : ");
                for course in self.courses.iter() {
                    println!("Code : {}, Title : {}", course.code, course.title)
                }
            }
            EnrollmentStatus::Completed => {
                println!("Enrollment Status : Completed");
            }
            EnrollmentStatus::Suspended(reason) => {
                println!("Enrollment Status : Suspended");
                println!("Reason of Suspension : {}", reason);
            }
            EnrollmentStatus::DroppedOut => {
                println!("Enrollment Status : Dropped Out");
            }
        }
    }

    fn update_status(&mut self, new_status: EnrollmentStatus) {
        self.enroll_status = new_status;
    }

    fn is_active(&self) -> bool {
        self.enroll_status == EnrollmentStatus::Enrolled
    }

    // Extra Challenge
    fn find_course(&self, code: &str) -> Option<&Course> {
        for course in self.courses.iter() {
            if code == course.code {
                return Some(course);
            }
        }
        None
    }
}

fn main() {
    // Student 1
    let mut student1 = Student::new(
        87,
        String::from("Badhon"),
        EnrollmentStatus::Enrolled,
        Vec::new(),
    );

    // Student 2
    let mut student2 = Student::new(
        83,
        String::from("Joya"),
        EnrollmentStatus::Enrolled,
        Vec::new(),
    );

    // Add courses to student 1
    student1.enroll_course(Course {
        code: String::from("CSE207"),
        title: String::from("Data Structures and Algorithms II"),
        credit: 3,
    });

    student1.enroll_course(Course {
        code: String::from("CSE208"),
        title: String::from("DSA II Sessional"),
        credit: 1,
    });

    // Add courses to student 2
    student2.enroll_course(Course {
        code: String::from("CSE215"),
        title: String::from("Database Systems"),
        credit: 3,
    });

    // Initially both students are active
    assert!(student1.is_active());
    assert!(student2.is_active());

    println!("=== Initial Status ===");
    student1.display();
    student2.display();

    // Suspend student 1
    student1.update_status(EnrollmentStatus::Suspended(String::from("Low attendance")));

    println!("\n=== After Suspending Student 1 ===");

    assert!(!student1.is_active());
    assert!(student2.is_active());

    student1.display();
    student2.display();

    // Reactivate student 1
    student1.update_status(EnrollmentStatus::Enrolled);

    println!("\n=== After Re-enrolling Student 1 ===");

    assert!(student1.is_active());
    assert!(student2.is_active());

    student1.display();
    student2.display();

    // Complete student 2
    student2.update_status(EnrollmentStatus::Completed);

    println!("\n=== After Completing Student 2 ===");

    assert!(student1.is_active());
    assert!(!student2.is_active());

    student1.display();
    student2.display();

    println!("\nAll student independence tests passed!");
}
