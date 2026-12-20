fn main() {
    let mut marks = 35;

    // Case 1: Multiple immutable references
    let r1 = &marks;
    let r2 = &marks;

    println!("Immutable references: {} {}", r1, r2);

    // Case 2: First mutable reference
    let ref1 = &mut marks;

    *ref1 += 5;

    // First borrow ends after its last use.

    // Case 3: Second mutable reference
    let ref2 = &mut marks;

    *ref2 += 10;

    println!("Final marks: {}", ref2);

    // Original variable is usable after the borrow ends.
    println!("Original variable: {}", marks);
}
