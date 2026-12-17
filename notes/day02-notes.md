# Day 02 — Functions and Expressions

**Date:** 17 December 2026

## 1. Function Basics

- Functions are declared using `fn`.
- `main()` is the entry point of an executable Rust program.
- Functions can accept parameters and return values.
- Parameter types must be explicitly declared.

Example:

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

## 2. Parameters and Arguments

- Parameters are variables declared in a function signature.
- Arguments are actual values passed when calling a function.

## 3. Return Values

- `-> Type` specifies the return type.
- Rust implicitly returns the final expression if it has no semicolon.
- The `return` keyword can also be used explicitly.

## 4. Statements vs Expressions

- Statements perform actions without producing a value.
- Expressions evaluate to values.
- A block can be an expression.
- The final expression of a block determines its resulting value.

## 5. Conditional Expressions

`if-else` can return values.

```rust
let maximum = if a > b { a } else { b };
```

Both branches must produce compatible types.

## 6. Important Practice

- Function implementation
- Recursive factorial
- Even/odd checking
- Maximum of three numbers
- Grade Calculator
- Standard input using `std::io`
- Parsing strings into numeric values
- Shadowing during type conversion

## 7. Mistakes and Lessons

1. Strict comparisons (`>`) can cause equality-related bugs.
2. Boundary conditions must be tested carefully.
3. Prefer threshold comparisons for grading systems.
4. Use `>=` when the requirement says "at least".
5. Avoid unnecessary if-else expressions when a Boolean expression is sufficient.

## 8. Testing

Used `cargo check`, `cargo run`, and `cargo test`.

**Status:** Completed.