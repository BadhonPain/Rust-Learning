# Day 09 — Error Handling in Rust

**Date:** 24 December 2026  

## 1. Result<T, E>

`Result<T, E>` is an enum used for operations that can succeed or fail.

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

- `Ok(value)` represents successful execution.
- `Err(error)` represents failure.

Example:

```rust
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("Division by zero"));
    }

    Ok(a / b)
}
```

## 2. Handling Result with match

```rust
match divide(10, 2) {
    Ok(value) => println!("{value}"),
    Err(error) => println!("{error}"),
}
```

The caller decides how to handle the success or failure.

## 3. unwrap() and expect()

- `unwrap()` extracts the Ok value or panics.
- `expect()` behaves similarly but accepts a custom panic message.

Avoid using them for expected runtime failures.

## 4. The ? operator

The `?` operator simplifies error propagation.

- If Result is Ok, extracts the value.
- If Result is Err, immediately returns the error from the current function.

Example:

```rust
fn parse_number(input: &str) -> Result<i32, std::num::ParseIntError> {
    input.parse::<i32>()
}

fn calculate(input: &str) -> Result<i32, std::num::ParseIntError> {
    let number = parse_number(input)?;

    Ok(number * 2)
}
```

## 5. map_err()

Transforms the error type or value while preserving successful results.

```rust
let age = input
    .parse::<u32>()
    .map_err(|_| String::from("Invalid age"))?;
```

## 6. parse()

Converts a string into another type.

```rust
let number = "85".parse::<i32>();
```

Returns a Result, not a plain integer.

## 7. Practical concepts learned

- Explicit error handling.
- Error propagation across functions.
- Returning structured data through Result.
- Combining structs, functions, and enums.
- Validating user input.
- Handling floating-point edge cases such as NaN.

## 8. Important distinction

Option<T> represents possible absence:

- Some(value)
- None

Result<T, E> represents possible success or failure:

- Ok(value)
- Err(error)

## 9. Practical project

Student Registration System:

- Student struct.
- Name validation.
- Age parsing and validation.
- CGPA parsing and validation.
- Result<Student, String>.
- Error propagation using ?.
- Pattern matching and struct destructuring.

## 10. Future topics

- Custom error enums.
- From and Error traits.
- Error propagation across application layers.
- Recoverable vs unrecoverable errors.