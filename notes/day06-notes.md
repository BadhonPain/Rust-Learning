# Day 06 — Slices

**Date:** 21 December 2026  
**Topic:** String Slices, Array Slices, and Passing Slices to Functions

---

## 1. What is a Slice?

A slice is a reference to a contiguous portion of a collection.

Instead of creating another owned collection, we can borrow a portion of an existing collection.

Example:

```rust
let language = String::from("Programming");

let part = &language[3..7];

println!("{part}");
```

Output:

```text
gram
```

Here:
- `language` owns the complete string.
- `part` borrows a portion of the string.
- Ownership is not transferred.
- The original string remains usable.

## 2. Slice Syntax

The general syntax is:

```rust
&collection[start..end]
```

- `start` is inclusive.
- `end` is exclusive.

Example:

```rust
let text = String::from("RustLang");
```

| Syntax | Result |
|---|---|
| `&text[0..4]` | `"Rust"` |
| `&text[4..8]` | `"Lang"` |
| `&text[..4]` | `"Rust"` |
| `&text[4..]` | `"Lang"` |
| `&text[..]` | `"RustLang"` |

## 3. String Slices (`&str`)

A string slice is a borrowed view into string data.

Example:

```rust
fn main() {
    let language = String::from("Rust Programming");

    let first_word = &language[0..4];
    let second_word = &language[5..16];

    println!("Original: {language}");
    println!("First word: {first_word}");
    println!("Second word: {second_word}");
}
```

### Difference between `String` and `&str`

| `String` | `&str` |
|---|---|
| Owned string type | Borrowed string slice |
| Growable and mutable when declared `mut` | Cannot modify the underlying string through an immutable `&str` |
| Owns its string data | Does not own the borrowed data |
| Can grow or shrink | Represents a view of existing string data |

A string literal such as `"Rust"` is also a `&str`.

Example:

```rust
let first: &str = "Rust";

let owned = String::from("Programming");
let second: &str = &owned[0..4];
```

Both `first` and `second` are string slices.

## 4. UTF-8 and String Indexing

Rust strings use UTF-8 encoding.

This means each Unicode character may occupy a different number of bytes.

Example:

```rust
let text = String::from("Hello");

println!("{}", text.len()); // 5
```

For Bengali:

```rust
let text = String::from("বাংলা");

println!("{}", text.len()); // 10
```

The string contains 5 Unicode characters but occupies 10 bytes.

**Important:** Rust string slice indexes represent byte positions, not character positions.

A slice boundary must be a valid UTF-8 character boundary. Otherwise, indexing can cause a runtime panic.

To count Unicode scalar values, we can use:

```rust
let count = text.chars().count();
```

## 5. Array Slices (`&[T]`)

Slices also work with arrays.

Example:

```rust
fn main() {
    let numbers = [10, 20, 30, 40, 50, 60];

    let part = &numbers[1..4];

    println!("Original: {:?}", numbers);
    println!("Slice: {:?}", part);
}
```

Output:

```text
Original: [10, 20, 30, 40, 50, 60]
Slice: [20, 30, 40]
```

Here:
- `numbers` owns the array.
- `part` borrows elements at indexes 1, 2 and 3.
- The original array retains ownership.

The type `&[i32]` represents an immutable slice of integers.

## 6. Array Slice Syntax

```rust
let numbers = [10, 20, 30, 40, 50];
```

| Syntax | Result |
|---|---|
| `&numbers[0..2]` | `[10, 20]` |
| `&numbers[2..5]` | `[30, 40, 50]` |
| `&numbers[..3]` | `[10, 20, 30]` |
| `&numbers[2..]` | `[30, 40, 50]` |
| `&numbers[..]` | Entire array |

## 7. Passing Slices to Functions

Slices make functions more flexible because they can accept collections of different lengths.

Less flexible approach:

```rust
fn calculate_sum(numbers: &[i32; 5]) -> i32 {
    numbers.iter().sum()
}
```

This function accepts only an array reference of exactly five integers.

More flexible approach:

```rust
fn calculate_sum(numbers: &[i32]) -> i32 {
    numbers.iter().sum()
}
```

Now we can pass arrays of different lengths:

```rust
fn main() {
    let numbers1 = [10, 20, 30];
    let numbers2 = [5, 10, 15, 20, 25];

    println!("{}", calculate_sum(&numbers1));
    println!("{}", calculate_sum(&numbers2));
}
```

Output:

```text
60
75
```

## 8. Useful Slice Operations

### `iter()`

Creates an iterator over references to elements.

```rust
let numbers = [10, 20, 30];

for number in numbers.iter() {
    println!("{number}");
}
```

### `max()`

Finds the maximum element and returns an `Option`.

```rust
let numbers = [10, 40, 20];

let maximum = numbers.iter().max();

println!("{:?}", maximum);
```

### `split_whitespace()`

Splits text into whitespace-separated borrowed string slices.

```rust
let text = "Rust is awesome";

let words = text.split_whitespace();

for word in words {
    println!("{word}");
}
```

It handles multiple spaces, tabs and newlines.

### `chars()`

Iterates over Unicode scalar values in a string.

```rust
let text = "বাংলা";

let count = text.chars().count();

println!("{count}");
```

## 9. Finding the First Word

A practical example using string slices:

```rust
fn first_word(text: &str) -> &str {
    let bytes = text.as_bytes();

    for (index, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &text[..index];
        }
    }

    text
}
```

This function:
1. Accepts a borrowed string slice.
2. Converts the string into UTF-8 bytes.
3. Iterates through the bytes with their indexes.
4. Finds the first ASCII space.
5. Returns a slice before that space.
6. Returns the entire string if no space exists.

The ASCII space byte cannot occur inside a multibyte UTF-8 character, so the returned boundary is valid.

## 10. Text Analyzer Mini-Project

The mini-project demonstrates returning a borrowed string slice together with a word count.

```rust
fn analyze_text(text: &str) -> (&str, usize) {
    let mut words = text.split_whitespace();

    let first_word = match words.next() {
        Some(word) => word,
        None => return ("NO WORDS FOUND", 0),
    };

    let word_count = 1 + words.count();

    (first_word, word_count)
}
```

Example:

```rust
let text = String::from("Rust Programming");

let (first_word, word_count) = analyze_text(&text);

println!("First Word: {first_word}");
println!("Word Count: {word_count}");
```

Output:

```text
First Word: Rust
Word Count: 2
```

The function returns `&str`, not a newly allocated `String`.

## 11. Additional Challenge — Count Long Words

Implementation:

```rust
fn count_long_words(text: &str, min_length: usize) -> usize {
    let words = text.split_whitespace();
    let mut long_words_count = 0;

    for word in words {
        if word.len() >= min_length {
            long_words_count += 1;
        }
    }

    long_words_count
}
```

This function counts words whose UTF-8 byte length is greater than or equal to `min_length`.

Example:

```rust
count_long_words("Rust is a systems programming language", 5);
```

Expected result:

```text
3
```

Note: `word.len()` counts bytes, not Unicode characters. Use `word.chars().count()` if the requirement is to count Unicode scalar values.

## 12. Important Takeaways

- A slice is a reference to a contiguous portion of a collection.
- String slices use the `&str` type.
- Array slices use types such as `&[i32]`.
- Slice start indexes are inclusive and end indexes are exclusive.
- Slices do not take ownership of the underlying collection.
- Rust strings use UTF-8 encoding.
- String indexes are byte positions, not character positions.
- `split_whitespace()` is useful for splitting text into words.
- `&[T]` allows functions to accept slices of different lengths.
- Borrowed slices must not outlive the data they reference.

---

## 13. Programs Implemented

Folder: `01-fundamentals/day06-slices/`

1. `string_slices.rs` — String slicing and range syntax.
2. `array_slices.rs` — Array slicing.
3. `slice_functions.rs` — Passing slices to functions.
4. `text_analyzer_fixed.rs` — Practical mini-project using borrowed string slices.

## 14. Next Topic

**Day 07 — Structs**

Planned concepts:
- Defining structs.
- Creating struct instances.
- Accessing and modifying fields.
- Mutable structs.
- Tuple structs and unit-like structs.
- Methods and associated functions.
- The `impl` block.
- Practical exercises and a mini-project.