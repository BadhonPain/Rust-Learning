# Day 05 — References and Borrowing

**Date:** 20 December 2026  
**Topic:** References (`&T`), Mutable References (`&mut T`), and Borrowing Rules

---

## 1. What is Borrowing?

Borrowing allows us to access a value without taking ownership of it.

Instead of transferring ownership to a function, we can pass a reference to that value.

In Rust, references are created using the `&` operator.

```rust
let name = String::from("Badhon");

let reference = &name;

println!("Original: {name}");
println!("Reference: {reference}");
```

Here:
- `name` owns the `String`.
- `reference` borrows the value.
- Ownership is not transferred.
- The original value remains usable.

---

## 2. Immutable References (`&T`)

An immutable reference allows us to read a value but not modify it.

```rust
fn get_length(text: &str) -> usize {
    text.len()
}

fn main() {
    let name = String::from("Badhon");

    println!("Length: {}", get_length(&name));
    println!("Original name: {name}");
}
```

### Important points

- We can create multiple immutable references to the same value.
- Immutable references cannot modify the borrowed value.
- Creating an immutable reference does not transfer ownership.
- `&String` can often be automatically coerced into `&str`.

Example:

```rust
let name = String::from("Rust");

let ref1 = &name;
let ref2 = &name;
let ref3 = &name;

println!("{ref1} {ref2} {ref3}");
```

All three references can coexist.

---

## 3. Mutable References (`&mut T`)

A mutable reference allows us to modify the borrowed value without taking ownership.

To create one, the original variable must be mutable.

```rust
fn append_suffix(text: &mut String) {
    text.push_str(" is Awesome!");
}

fn main() {
    let mut name = String::from("Rust");

    append_suffix(&mut name);

    println!("{name}");
}
```

Output:

```text
Rust is Awesome!
```

### Important points

- The original variable must be declared with `mut`.
- Use `&mut` to create a mutable reference.
- A mutable reference can modify the original value.
- Ownership remains with the original variable.

---

## 4. The Borrowing Rules

Rust enforces borrowing rules at compile time to prevent data races and unsafe memory access.

There are two main rules:

**Rule 1:** We can have any number of immutable references to a value at the same time.

```rust
let number = 10;

let r1 = &number;
let r2 = &number;
let r3 = &number;

println!("{r1} {r2} {r3}");
```

This is valid.

**Rule 2:** We can have only one active mutable reference to a value at a time.

```rust
let mut number = 10;

let r1 = &mut number;

*r1 += 5;

println!("{r1}");
```

This is valid.

But the following is invalid:

```rust
let mut number = 10;

let r1 = &mut number;
let r2 = &mut number;

*r1 += 5;
*r2 += 10;
```

Both mutable borrows overlap because `r1` is used after `r2` is created.

The compiler rejects this code.

### Can immutable and mutable references coexist?

Not while their borrows overlap.

```rust
let mut number = 10;

let r1 = &number;
let r2 = &number;

println!("{r1} {r2}");

let r3 = &mut number;
*r3 += 5;

println!("{r3}");
```

This is valid because the immutable references are no longer used when the mutable borrow begins.

---

## 5. Non-Lexical Lifetimes (NLL)

Rust uses Non-Lexical Lifetimes (NLL) to determine how long a reference needs to remain active.

A borrow can end after its last use, even if the reference variable remains within the same lexical scope.

Example:

```rust
fn main() {
    let mut number = 10;

    let ref1 = &mut number;

    *ref1 += 5;

    let ref2 = &mut number;

    *ref2 += 10;

    println!("{number}");
}
```

Output:

```text
25
```

Why does this compile?

1. `ref1` borrows `number` mutably.
2. We use `ref1` to increase the value.
3. After its last use, the first borrow can end.
4. `ref2` can now borrow `number` mutably.
5. The second reference modifies the value.

**Remember:** The important factor is not whether a reference variable is still in scope, but whether its borrow is still active.

---

## 6. Dereferencing (`*`)

The `*` operator is used to access the value behind a reference.

Example:

```rust
let mut number = 10;

let reference = &mut number;

*reference += 5;

println!("{number}");
```

Output:

```text
15
```

Here, `reference` stores a mutable reference to `number`.

We use `*reference` to modify the actual value.

---

## 7. Borrowing in Functions

Functions can accept references as parameters instead of taking ownership.

### Immutable borrowing

```rust
fn display_name(name: &String) {
    println!("Name: {name}");
}

fn main() {
    let name = String::from("Badhon");

    display_name(&name);

    println!("Still usable: {name}");
}
```

### Mutable borrowing

```rust
fn update_name(name: &mut String) {
    name.push_str(" Pain");
}

fn main() {
    let mut name = String::from("Badhon");

    update_name(&mut name);

    println!("{name}");
}
```

This makes functions more flexible because they can access or modify values without taking ownership.

---

## 8. Difference Between `&String` and `&str`

| `&String` | `&str` |
|---|---|
| Reference to a `String` | String slice |
| Refers to a heap-allocated `String` object | Can refer to a `String` or a string literal |
| Less flexible for general string input | More flexible as a function parameter |

Example:

```rust
fn print_text(text: &str) {
    println!("{text}");
}

fn main() {
    let name = String::from("Rust");

    print_text(&name);
    print_text("Learning Rust");
}
```

Using `&str` as a function parameter is generally preferred when the function only needs to read string data.

---

## 9. Ownership vs Borrowing

| Ownership | Borrowing |
|---|---|
| Transfers responsibility for a value | Temporarily accesses a value |
| May move a non-`Copy` value | Does not transfer ownership |
| Original owner may no longer use a moved value | Original owner remains responsible |
| Example: `let b = a;` | Example: `let b = &a;` |

Example:

```rust
fn main() {
    let first = String::from("Rust");

    let second = first; // Ownership moves

    println!("{second}");

    let third = String::from("Borrowing");

    let reference = &third; // Borrowing

    println!("{reference}");
    println!("{third}");
}
```

---

## 10. Practice Programs

The following programs were implemented or practiced during this session:

1. `immutable_borrowing.rs` — Multiple immutable references.
2. `mutable_borrowing.rs` — Modifying a value through a mutable reference.
3. `borrowing_rules.rs` — Understanding borrowing restrictions and NLL.
4. `function_borrowing.rs` — Passing references to functions.
5. `student_marks_manager.rs` — A mini-project using immutable and mutable borrowing.

### Student Marks Manager — Key Concepts

```rust
fn increase_marks(marks: &mut i32, amount: i32) {
    *marks += amount;
}

fn has_passed(marks: &i32) -> bool {
    *marks >= 40
}

fn display_marks(marks: &i32) {
    println!("Final Marks: {marks}");
}
```

This example demonstrates:
- Mutable borrowing to update marks.
- Immutable borrowing to check pass status.
- Immutable borrowing to display values.
- Original variables remain usable after function calls.

---

## 11. Important Takeaways

- Borrowing allows access to values without transferring ownership.
- `&T` creates an immutable reference.
- `&mut T` creates a mutable reference.
- Multiple immutable references are allowed simultaneously.
- Only one active mutable reference is allowed at a time.
- Immutable and mutable borrows cannot overlap.
- NLL allows a borrow to end after its last use.
- The `*` operator dereferences a reference.
- `&str` is generally a flexible parameter type for read-only string functions.
- Borrowing helps Rust ensure memory safety at compile time.

---

## 12. Next Topic

**Day 06 — Slices**

Planned concepts:
- What are slices?
- String slices (`&str`).
- Array slices (`&[T]`).
- Slice syntax and indexing.
- String literals and string slices.
- Passing slices to functions.
- Practical exercises using strings and arrays.

