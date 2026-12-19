# Day 04 — Ownership in Rust

## 1. Introduction to Ownership

Ownership is Rust's most important memory-management feature. It allows Rust to manage memory safely without requiring a garbage collector.

Ownership determines:
- Who is responsible for a value.
- How values are transferred.
- When memory is released.

## 2. Three Ownership Rules

Rust follows three fundamental ownership rules:

1. Each value in Rust has an owner.
2. There can only be one owner at a time.
3. When the owner goes out of scope, the value is dropped.

Example:

```rust
fn main() {
    let name = String::from("Rust");

    println!("{name}");
}
```

Here, `name` owns the String. When `main()` finishes, `name` goes out of scope and Rust automatically drops the String.

## 3. Stack vs Heap

### Stack

- Stores values with a known, fixed size.
- Memory allocation and deallocation are generally fast.
- Examples: `i32`, `f64`, `bool`, and `char`.

### Heap

- Stores dynamically sized data.
- Memory is allocated at runtime.
- Examples: `String` and `Vec<T>`.

A `String` stores its metadata (pointer, length, and capacity) in the stack, while its string data is stored in the heap.

## 4. Move Semantics

When assigning a non-Copy value to another variable, Rust moves ownership instead of performing an automatic deep copy.

Example:

```rust
fn main() {
    let first = String::from("Rust");
    let second = first;

    println!("{second}");

    // println!("{first}"); // Compilation error
}
```

**Explanation:**

- `first` initially owns the String.
- `second = first` transfers ownership to `second`.
- `first` can no longer be used.
- `second` becomes the new owner.

Important: The heap allocation is not destroyed during the move. Its ownership is transferred.

## 5. The Copy Trait

Types implementing the `Copy` trait are copied during assignment instead of having their ownership moved.

Example:

```rust
fn main() {
    let x = 100;
    let y = x;

    println!("x = {x}");
    println!("y = {y}");
}
```

Both variables remain valid because `i32` implements `Copy`.

### Common Copy types

- Integer types (`i32`, `u64`, etc.)
- Floating-point types (`f32`, `f64`)
- `bool`
- `char`
- Tuples containing only Copy types.

Examples:

```rust
let a = 10;
let b = a; // Copy

let x = (10, true, 'R');
let y = x; // Copy
```

## 6. The Clone Trait

`clone()` explicitly creates an independent copy of a value.

Unlike Copy, cloning can involve additional memory allocation and copying heap data.

Example:

```rust
fn main() {
    let first = String::from("Rust");
    let second = first.clone();

    println!("First: {first}");
    println!("Second: {second}");
}
```

Both variables are valid because `clone()` creates a separate String.

### Copy vs Clone

| Copy | Clone |
|---|---|
| Implicit duplication | Explicit duplication |
| Usually inexpensive | May be expensive |
| Requires the Copy trait | Requires the Clone trait |
| Used during assignment for Copy types | Called using `.clone()` |

**Remember:** Every Copy type also implements Clone, but not every Clone type implements Copy.

## 7. Ownership and Functions

When a non-Copy value is passed to a function, ownership moves to the function parameter.

Example:

```rust
fn process(text: String) {
    println!("Inside function: {text}");
}

fn main() {
    let message = String::from("Ownership");

    process(message);

    // println!("{message}"); // Compilation error
}
```

**Explanation:**

1. `message` initially owns the String.
2. Calling `process(message)` transfers ownership.
3. The function parameter `text` becomes the owner.
4. When `process()` finishes, `text` goes out of scope and the String is dropped.
5. The original `message` cannot be used afterward.

### Keeping the original value

We can use `.clone()`:

```rust
fn process(text: String) {
    println!("Inside function: {text}");
}

fn main() {
    let message = String::from("Ownership");

    process(message.clone());

    println!("Outside function: {message}");
}
```

Here, the function receives a separate String, so the original remains valid.

### Passing Copy types

Copy types remain usable after being passed to a function.

```rust
fn print_roll(roll: i32) {
    println!("Inside function: {roll}");
}

fn main() {
    let roll = 87;

    print_roll(roll);

    println!("Outside function: {roll}");
}
```

## 8. Scope and Drop

A scope is a region of code in which a variable is valid.

When a variable goes out of scope, Rust automatically drops its owned value.

Example:

```rust
fn main() {
    {
        let message = String::from("Hello Rust");
        println!("{message}");
    }

    // println!("{message}"); // Compilation error
}
```

The inner scope ends, so `message` is dropped and can no longer be accessed.

Rust also provides `drop()` to explicitly drop a value before its scope ends.

```rust
fn main() {
    let message = String::from("Rust");

    drop(message);

    // println!("{message}"); // Compilation error
}
```

## 9. Composite Types and Copy

A tuple implements `Copy` only if every element inside it implements `Copy`.

### Example 1: All elements implement Copy

```rust
let a = (10, true, 'R');
let b = a;

println!("{:?}", a); // Valid
```

The tuple implements `Copy` because all three elements implement `Copy`.

### Example 2: One element does not implement Copy

```rust
let a = (String::from("Rust"), 10);
let b = a;

// println!("{:?}", a); // Compilation error
```

The tuple does not implement `Copy` because `String` does not implement `Copy`.

**Important:** Even if some elements implement Copy, one non-Copy element prevents the entire tuple from implementing Copy.

## 10. Common Copy vs Move Classification

| Type | Behavior |
|---|---|
| `i32` | Copy |
| `f64` | Copy |
| `bool` | Copy |
| `char` | Copy |
| `String` | Move |
| `Vec<i32>` | Move |
| `(i32, i32)` | Copy |
| `(String, i32)` | Move |

## 11. Important Takeaways

- Ownership is responsible for memory safety in Rust.
- Assignment does not always mean copying.
- Non-Copy values transfer ownership during assignment.
- `String` and `Vec<T>` do not implement Copy.
- `.clone()` creates an independent copy.
- Passing a String to a function transfers ownership unless it is cloned.
- Copy types remain usable after assignment or being passed to functions.
- A composite type implements Copy only when all its elements implement Copy.

## 12. What's Next?

**Day 05 — Borrowing**

Next, we will learn how to access values without taking ownership.

Topics:
- References (`&T`)
- Mutable references (`&mut T`)
- Immutable borrowing
- Mutable borrowing
- Borrowing rules
- Ownership vs Borrowing