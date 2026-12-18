# Day 03 — Control Flow in Rust

**Date:** 18 December 2026  
**Topics:** Loops, Break, Continue, Loop Labels, Match Expressions

## 1. Loop

The `loop` keyword creates an infinite loop that continues until explicitly terminated using `break`.

```rust
fn main() {
    let mut counter = 1;

    loop {
        println!("{counter}");
        counter += 1;

        if counter > 5 {
            break;
        }
    }
}
```

### Returning values from loops

Rust allows `loop` to return a value using `break`.

```rust
let mut counter = 0;

let result = loop {
    counter += 1;

    if counter == 5 {
        break counter * 2;
    }
};

println!("{result}"); // 10
```

If the loop's returned value is not assigned or otherwise used, it is discarded.

## 2. While Loop

A `while` loop executes as long as its condition evaluates to `true`.

```rust
let mut number = 1;

while number <= 5 {
    println!("{number}");
    number += 1;
}
```

The condition is checked before every iteration.

## 3. For Loop

The `for` loop is commonly used to iterate over ranges and collections.

```rust
for i in 1..5 {
    println!("{i}");
}
```

### Range operators

- `1..5` — 1, 2, 3, 4 (exclusive ending).
- `1..=5` — 1, 2, 3, 4, 5 (inclusive ending).

### Reverse iteration

```rust
for i in (1..=5).rev() {
    println!("{i}");
}
```

Output: 5, 4, 3, 2, 1.

## 4. Break and Continue

### Break

Terminates the current loop immediately.

### Continue

Skips the remaining statements in the current iteration and moves to the next iteration.

```rust
for i in 1..=10 {
    if i == 3 {
        continue;
    }

    if i == 8 {
        break;
    }

    println!("{i}");
}
```

Output: 1, 2, 4, 5, 6, 7.

## 5. Nested Loops and Loop Labels

Rust supports labeled loops to control an outer loop from an inner loop.

```rust
'outer: for i in 1..=3 {
    for j in 1..=3 {
        if i == 2 && j == 2 {
            break 'outer;
        }

        println!("{i}, {j}");
    }
}
```

`break 'outer` terminates the outer loop.

## 6. Match Expressions

`match` is a powerful control-flow construct that compares a value against different patterns.

```rust
let number = 2;

match number {
    1 => println!("One"),
    2 => println!("Two"),
    3 => println!("Three"),
    _ => println!("Something else"),
}
```

The `_` pattern is a catch-all pattern.

### Match as an expression

```rust
let number = 3;

let result = match number {
    1 => "One",
    2 => "Two",
    3 => "Three",
    _ => "Unknown",
};
```

The result of the matching arm is assigned to `result`.

### Multiple patterns

The `|` operator allows multiple patterns in one arm.

```rust
match number {
    1 | 2 | 3 => println!("Small"),
    4 | 5 | 6 => println!("Medium"),
    _ => println!("Large"),
}
```

### Range patterns

```rust
match score {
    80..=100 => println!("A+"),
    70..=79 => println!("A"),
    60..=69 => println!("A-"),
    50..=59 => println!("B"),
    0..=49 => println!("F"),
    _ => println!("Invalid"),
}
```

Rust requires exhaustive matching: all possible cases must be covered.

## 7. Comparison of Loop Types

| Loop | Main purpose |
|---|---|
| `loop` | Repetition until explicitly stopped |
| `while` | Repetition while a condition is true |
| `for` | Iterating over ranges and collections |

## 8. Practical Exercises Completed

1. Multiplication Table
   - Used `for` loop.
   - Accepted user input.
   - Printed multiplication table from 1 to 10.

2. Prime Checker
   - Used conditional statements and loops.
   - Handled negative numbers and values below 2.
   - Identified prime and non-prime numbers.

3. Menu-driven Calculator
   - Used `loop` to keep the application running.
   - Used `match` to select arithmetic operations.
   - Implemented separate arithmetic functions.
   - Handled invalid operations and division by zero.

## 9. Important Lessons

- `loop` can return values through `break`.
- `while` checks its condition before each iteration.
- `for` is useful for range and collection iteration.
- `break` terminates a loop; `continue` skips an iteration.
- Loop labels allow control over nested loops.
- `match` must be exhaustive.
- `match` can return values and supports multiple patterns and ranges.

## 10. Next Learning Target

**Day 04 — Ownership**

- Ownership rules.
- Move semantics.
- Stack vs Heap.
- `Copy` and `Clone`.
- Ownership transfer between functions.