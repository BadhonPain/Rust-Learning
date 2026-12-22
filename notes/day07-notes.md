# Day 07 — Structs in Rust

**Date:** 22 December 2026  
**Section:** 01 - Fundamentals

## 1. What is a Struct?

A struct (structure) is a custom data type that groups related values into one meaningful unit.

```rust
struct Student {
    name: String,
    age: u32,
    cgpa: f64,
}
```

- `Student` is the struct name.
- `name`, `age`, and `cgpa` are fields.
- Each field has its own data type.

## 2. Creating Struct Instances

```rust
let student = Student {
    name: String::from("Badhon"),
    age: 22,
    cgpa: 3.89,
};
```

A struct definition declares a type. An instance is an actual value of that type.

## 3. Debug Formatting

Use `#[derive(Debug)]` to enable debug formatting.

```rust
#[derive(Debug)]
struct Student {
    name: String,
    age: u32,
}

fn main() {
    let student = Student {
        name: String::from("Badhon"),
        age: 22,
    };

    println!("{:?}", student);
    println!("{:#?}", student);
}
```

## 4. Accessing Fields

Use the dot operator.

```rust
println!("{}", student.name);
println!("{}", student.age);
```

## 5. Mutable Structs

The entire instance must be declared mutable to modify its fields.

```rust
let mut student = Student {
    name: String::from("Badhon"),
    age: 22,
};

student.age = 23;
```

## 6. Struct Update Syntax

Reuse fields from another instance using `..`.

```rust
let student2 = Student {
    name: String::from("Joya"),
    age: 21,
    ..student1
};
```

Ownership rules still apply. Non-Copy fields can be moved, while Copy fields are copied.

## 7. Tuple Structs

Tuple structs contain fields without explicit field names.

```rust
struct Point(i32, i32);

let point = Point(10, 20);

println!("{}", point.0);
println!("{}", point.1);
```

Different tuple struct types remain distinct even when their fields have identical types.

## 8. Unit-like Structs

A unit-like struct has no fields.

```rust
struct Marker;

let marker = Marker;
```

## 9. Implementing Methods

Use an `impl` block to define functionality associated with a struct.

```rust
struct Student {
    name: String,
    marks: f64,
}

impl Student {
    fn display(&self) {
        println!("{}", self.name);
    }
}
```

## 10. Method Receivers

| Syntax | Meaning |
|---|---|
| `&self` | Immutable borrow of the instance |
| `&mut self` | Mutable borrow of the instance |
| `self` | Takes ownership of the instance |

Example:

```rust
fn update_marks(&mut self, marks: f64) {
    self.marks = marks;
}
```

## 11. Associated Functions

Functions inside an `impl` block that do not receive `self` are associated functions.

```rust
impl Student {
    fn new(name: String, marks: f64) -> Self {
        Self { name, marks }
    }
}

let student = Student::new(String::from("Badhon"), 85.0);
```

`Self` represents the current implementing type.

`self` represents the current instance received by a method.

## 12. Ownership and Partial Moves

When a non-Copy field is moved out of a struct, the original struct becomes partially moved.

```rust
let student_name = student.name;
```

The original `student.name` can no longer be accessed, but independent Copy fields can still be accessed.

Borrowing avoids transferring ownership:

```rust
let student_name = &student.name;
```

## 13. Option and References in Practice

The highest-scorer challenge introduced:

```rust
fn highest_scorer(students: &[Student]) -> Option<&Student>
```

- `&[Student]` borrows a slice of students.
- `Option<&Student>` represents either a student reference or no result.
- `Some(...)` represents a result.
- `None` represents an empty collection.

## 14. Practical Applications

Completed:

1. Student information management.
2. Employee information and updates.
3. Rectangle area calculation.
4. Bank account operations.
5. Student Management System.
6. Highest-scoring student selection.

## 15. Key Takeaways

- Structs group related information.
- Fields can have different types.
- Struct instances follow ownership rules.
- Mutable instances allow field modification.
- `impl` attaches methods and associated functions.
- `&self` borrows immutably.
- `&mut self` borrows mutably.
- `Self` refers to the implementing type.
- Structs can be combined with slices, loops, references, and Option.

**Next topic:** Day 08 — Enums and pattern matching.