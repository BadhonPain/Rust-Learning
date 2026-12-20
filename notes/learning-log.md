# Rust Learning Log

## Day 1 — 16 December 2026

**Topics:** Variables, Mutability, Constants, Shadowing, Data Types, Input and Output.

### Completed
- [x] Knowledge check
- [x] Personal information program
- [x] Temperature converter
- [x] Simple calculator
- [x] Student Profile Generator
- [x] Code review and improvements

### Key Takeaways
- Variables are immutable by default.
- `mut` enables reassignment.
- Shadowing creates a new binding.
- `usize` depends on the target architecture.
- `f64` is useful for precise fractional calculations.
- `read_line()` requires a mutable String reference.

### Areas to Improve
- Floating-point precision
- Input validation
- Idiomatic String handling

## Day 02 — 17 December 2026

**Topic:** Functions and Expressions

### Completed
- Function declarations and calls
- Parameters and arguments
- Return types and implicit returns
- Statements vs expressions
- Conditional expressions
- Recursive factorial
- Grade Calculator mini-project
- Rust standard input and parsing

### Challenges
- Handling equality in maximum calculations.
- Correctly handling grading boundaries.
- Understanding the difference between expressions and statements.

### Improvements
- Replaced unnecessary conditional returns with Boolean expressions.
- Corrected maximum-of-three implementation.
- Fixed grade thresholds and passing conditions.
- Added boundary test cases.

### Status
Completed successfully.

---

## Day 03 — 18 December 2026

**Topic:** Control Flow in Rust

### Concepts Learned
- `loop`, `while`, and `for`.
- `break` and `continue`.
- Returning values from loops.
- Nested loops and loop labels.
- `match` expressions.
- Pattern matching, multiple patterns, and range patterns.

### Practical Work
- [x] Multiplication Table
- [x] Prime Checker
- [x] Menu-driven Calculator
- [x] Unit tests for binary programs

### Knowledge Check
- Understood loop execution and termination.
- Understood inclusive and exclusive ranges.
- Practiced `continue`.
- Reviewed exhaustive matching and catch-all patterns.

### Challenges / Improvements
- Initially misunderstood how a discarded loop result behaves.
- Needed clarification about exhaustive `match` expressions.
- Improved calculator menu validation and division-by-zero handling.
- Learned to improve prime-checking efficiency using divisor bounds.

### Status
**Day 03 — Learning and practical exercises completed.**

# Day 04 — Ownership

**Date:** 19 December 2026  
**Topic:** Ownership and Memory Management  
**Status:** Learning completed; practical checks and GitHub workflow pending.

### What I learned

Today I learned one of Rust's most important concepts: **Ownership**.

Topics covered:

- The three fundamental ownership rules.
- Stack and heap memory concepts behind ownership.
- Move semantics and ownership transfer.
- The `Copy` and `Clone` traits.
- How ownership behaves when passing values to functions.
- Scope and when values are dropped.
- How tuples behave with the `Copy` trait.

### Key concepts understood

1. Every value in Rust has an owner.
2. A value can have only one owner at a time.
3. When the owner goes out of scope, the value is dropped.
4. Types implementing `Copy` are copied rather than moved during assignment.
5. Types such as `String` and `Vec<T>` do not implement `Copy`.
6. `clone()` explicitly creates an independent copy of a value.
7. Passing a non-Copy value to a function transfers ownership to the function parameter.
8. A tuple implements `Copy` only when all its elements implement `Copy`.

### Practical exercises

Implemented and analyzed examples involving:

- Copy vs Move.
- Cloning String values.
- Passing ownership to functions.
- Scope and drop behavior.
- Student record ownership.

### Knowledge assessment

- Ownership fundamentals: Understood.
- Copy vs Move: Understood.
- Clone vs Copy: Understood.
- Function ownership: Understood.
- Composite types and Copy semantics: 4/4 correct in the final assessment.

**Mistake identified:** Initially classified `Vec<i32>` as Copy. Corrected after understanding that `Vec<T>` owns heap-allocated data and does not implement `Copy`.

### Reflection

Today I understood why Rust prevents multiple unintended owners of the same heap allocation. Ownership makes memory management safer without requiring a garbage collector.

I also learned that a tuple's Copy behavior depends on every element inside it.


**Personal note:** I was feeling unwell today, so the session took longer than expected. I focused on understanding the concepts rather than rushing through the schedule.

## Day 05 — References and Borrowing

**Date:** 20 December 2026

### Topics Covered
- References
- Immutable borrowing
- Mutable borrowing
- Borrowing rules
- Non-Lexical Lifetimes
- &str vs &String
- Borrowing in functions

### Practical Work
- Immutable borrowing experiment
- Mutable borrowing experiment
- Borrowing rules and NLL experiment
- Function borrowing
- Student Marks Manager

### Key Learnings
- References allow access without transferring ownership.
- Multiple immutable references are allowed.
- Only one active mutable reference is allowed.
- NLL determines borrow lifetimes based on actual usage.
- Mutable borrowing requires a mutable original variable.

### Status
Completed — exercises, mini-project and unit tests.