# Day 08 — Enums and Pattern Matching

**Date:** 22 December 2026  

## 1. Enums

Enums define a type that can have multiple possible variants.

```rust
enum TrafficLight {
    Red,
    Yellow,
    Green,
}
```

Each variant represents a possible value of the enum.

## 2. Enums with Data

Variants can hold associated data.

```rust
enum Notification {
    Email(String),
    Sms(String),
    Push(String),
}
```

Different variants can also hold different types or numbers of values.

## 3. Pattern Matching with `match`

`match` checks a value against different patterns.

```rust
match notification {
    Notification::Email(message) => println!("Email: {message}"),
    Notification::Sms(message) => println!("SMS: {message}"),
    Notification::Push(message) => println!("Push: {message}"),
}
```

- Every possible case must be handled unless a wildcard `_` is used.
- `match` can be used as an expression.
- Patterns can destructure values.

## 4. `if let`

Useful when we only care about one particular pattern.

```rust
if let LoginStatus::LoggedIn(user) = status {
    println!("Welcome, {user}");
}
```

If we need to preserve the original value, we can match by reference:

```rust
if let LoginStatus::LoggedIn(user) = &status {
    println!("Welcome, {user}");
}
```

## 5. Option<T>

`Option<T>` represents a value that may or may not exist.

```rust
enum Option<T> {
    Some(T),
    None,
}
```

Example:

```rust
let number: Option<i32> = Some(10);
let empty: Option<i32> = None;
```

It makes the possibility of absence explicit in the type system.

## 6. Pattern Matching and References

Matching by reference allows us to inspect data without taking ownership.

```rust
match &self.enroll_status {
    EnrollmentStatus::Enrolled => println!("Enrolled"),
    EnrollmentStatus::Suspended(reason) => {
        println!("Suspended: {reason}");
    }
    EnrollmentStatus::Completed => println!("Completed"),
    EnrollmentStatus::DroppedOut => println!("Dropped out"),
}
```

## 7. Practical Project — University Enrollment System

Implemented:

- `EnrollmentStatus` enum with four variants.
- `Course` struct.
- `Student` struct containing a `Vec<Course>`.
- Constructor using `Self`.
- `enroll_course()` using mutable borrowing.
- `display()` using pattern matching.
- `update_status()` to change enrollment status.
- `is_active()` to check enrollment.
- `find_course()` returning `Option<&Course>`.

## Key Takeaways

- Enums represent a value that can belong to one of several variants.
- Enum variants can carry data.
- `match` supports exhaustive pattern matching.
- `if let` is useful for checking one specific pattern.
- `Option<T>` represents possible absence.
- Borrowing enum data avoids unnecessary moves and clones.
- Separate struct instances maintain independent state.
