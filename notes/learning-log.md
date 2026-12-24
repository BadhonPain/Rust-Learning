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

## Day 06 — Slices

**Date:** 21 December 2026

**Status:** Completed

### Topics Covered

- Introduction to slices.
- String slices (`&str`).
- Slice range syntax and indexing.
- Array slices (`&[T]`).
- UTF-8 byte indexing and character boundaries.
- Passing slices to functions.
- Useful methods: `iter()`, `max()`, `split_whitespace()`, and `chars()`.

### Programs Implemented

- `string_slices.rs`
- `array_slices.rs`
- `slice_functions.rs`
- `text_analyzer.rs`

### Exercises Completed

1. Predicted the output of string slicing operations.
2. Practiced array slicing and understood that slices don't transfer ownership.
3. Implemented `find_max()` using an integer slice.
4. Explained the differences between `String`, `&str`, `&[i32]`, and `&[i32; 5]`.
5. Built a Text Analyzer mini-project.
6. Implemented `count_long_words()` and tested multiple edge cases.

### Key Learnings

- A slice borrows a contiguous portion of an existing collection.
- String slices use byte offsets, so UTF-8 character boundaries matter.
- Array slices can work with collections of different lengths.
- Functions accepting slices are more flexible than functions accepting references to fixed-size arrays.
- Returning `&str` allows a function to return borrowed text without allocating a new `String`.
- `split_whitespace()` handles multiple spaces, tabs, and newlines.
- `String::len()` and `str::len()` count bytes, while `chars().count()` counts Unicode scalar values.

### Challenges / Improvements

- Initially, the Text Analyzer had edge cases involving empty input, strings without spaces, and multiple spaces.
- Improved the implementation using `split_whitespace()`.
- Learned to distinguish byte length from Unicode character count.
- Practiced checking expected outputs instead of blindly trusting test cases.

### Reflection

Today I strengthened my understanding of borrowing by learning how slices provide access to specific portions of strings and arrays without transferring ownership.

I also learned how to write more flexible functions using `&str` and `&[i32]`.

The Text Analyzer mini-project helped connect slices, iterators, borrowing, and tuples in a practical implementation.


## Day 07 — Structs

**Date:** 22 December 2026

**Status:** Completed

### Topics Learned

- Struct definitions and instances.
- Named-field structs.
- Field access using the dot operator.
- Mutable struct instances.
- Struct update syntax.
- Tuple structs.
- Unit-like structs.
- Debug trait and formatting.
- Implementing methods using `impl`.
- Immutable and mutable method receivers.
- Associated functions.
- `Self` versus `self`.
- Ownership and partial moves in structs.

### Exercises Completed

**Exercise 1: Student Information**
- Created three Student instances.
- Displayed student information using Debug formatting.
- Accessed individual fields.

**Exercise 2: Employee**
- Created an Employee struct.
- Updated salary and experience using a mutable instance.

**Exercise 3: Rectangle**
- Implemented a tuple struct.
- Created an area-calculation method.

**Exercise 4: Bank Account**
- Implemented deposit, withdrawal, and balance methods.
- Tested successful and unsuccessful transactions.
- Rejected negative transaction amounts.

### Independent Project: Student Management System

Implemented:
- Student constructor.
- Marks validation.
- Student information display.
- Pass/fail checking.
- Marks updating.
- Grade calculation.
- Highest-scoring student selection.

### Important Concepts Reinforced

- Struct fields follow Rust ownership rules.
- Moving a String field can cause a partial move.
- Borrowing allows access without transferring ownership.
- Mutable methods require mutable instances.
- Associated functions can create instances without an existing instance.
- References can be returned without cloning data.

### Challenges / Areas to Improve

- Understanding `Self` versus `self`.
- Understanding partial moves.
- Learning more idiomatic iterator methods in future lessons.
- Improving validation and error handling.

### Reflection

Today I learned how to organize related data using custom types and attach behavior to those types through methods.

I successfully combined structs with ownership, borrowing, slices, loops, and conditional statements.

I also implemented a small Student Management System independently.


## Day 08 — Enums and Pattern Matching

**Date:** 23 December 2026

**Status:** Completed

### Topics Covered
- Enum declarations and variants
- Enums with associated data
- `match` expressions
- Pattern matching and destructuring
- Wildcard pattern `_`
- `if let`
- `Option<T>`, `Some(T)`, and `None`
- Matching enum values by reference

### Practical Implementation
Built a University Enrollment System using:
- `Student` and `Course` structs
- `EnrollmentStatus` enum
- Course enrollment and searching
- Student status updates
- Active-status checking
- Pattern matching for student information

### Validation
- Created two independent student instances.
- Added different courses to each student.
- Suspended and re-enrolled one student.
- Completed the other student.
- Verified independence using `assert!`.

**Result:** All student independence tests passed.

### Learning Reflection
Understood how enums represent multiple possible states and how pattern matching handles each state. Practiced combining structs, enums, ownership, borrowing, and `Option<T>` in a practical project.

## Day 09 — Error Handling

**Date:** 24 December 2026  

**Topic:** Result, Error Handling and Error Propagation

**Status:** Completed after practical implementation and review.

### Concepts covered
- Result<T, E>
- Ok and Err
- Handling Result with match
- unwrap() and expect()
- The ? operator
- parse()
- map_err()
- Error propagation across functions

### Exercises completed
- Safe division using Result.
- String-to-integer conversion.
- Square calculation with error propagation.
- Student Registration System.

### Practical implementation
Developed a Student Registration System using:

- Structs to represent Student information.
- Separate functions for age and CGPA validation.
- Result<Student, String> for returning structured data.
- Early returns for validation failures.
- Error propagation using ?.
- Struct destructuring with match.

### Important improvements identified
- Simplified name validation.
- Used map_err() and ? instead of repetitive match statements.
- Handled NaN in floating-point CGPA validation.
- Improved error messages and input normalization.

### Learning outcome

Understood how Rust handles recoverable errors explicitly and how errors can propagate through multiple functions without unnecessarily panicking.

### Next session

Day 10 — Collections in Rust (Vec<T>, String and HashMap<K, V>).
