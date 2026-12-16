# Rust Fundamentals — Day 1

## 1. Variables and Mutability

- `let` declares an immutable variable by default.
- `let mut` declares a mutable variable.
- Immutable variables cannot be reassigned.

## 2. Constants

- Declared using `const`.
- Require explicit type annotations.
- Cannot be mutable.
- Must be initialized with a constant expression.

Example:

```rust
const MAX_CGPA: f64 = 4.0;
```

## 3. Shadowing

Shadowing allows a new variable to reuse an existing variable's name.

```rust
let x = 10;
let x = x + 5;
```

It can also change the variable's type.

## 4. Basic Data Types

- Signed integers: `i8`, `i16`, `i32`, `i64`, `i128`, `isize`
- Unsigned integers: `u8`, `u16`, `u32`, `u64`, `u128`, `usize`
- Floating point: `f32`, `f64`
- Boolean: `bool`
- Character: `char`

## 5. Input and Output

- `println!()` prints formatted output.
- `String::new()` creates an empty String.
- `read_line()` reads terminal input.
- `trim()` removes surrounding whitespace.
- `parse()` converts text into another type.
- `expect()` handles errors by stopping execution with a message.

## 6. Important Learning

- Rust variables are immutable by default.
- `usize` depends on the target architecture.
- Use floating-point arithmetic when fractional precision is needed.
- Validate user input before performing calculations.