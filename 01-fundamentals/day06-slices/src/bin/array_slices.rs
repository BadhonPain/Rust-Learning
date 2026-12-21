fn main() {
    let numbers = [10, 20, 30, 40, 50, 60];

    let first_part = &numbers[0..3];
    let second_part = &numbers[3..6];

    println!("Original array: {:?}", numbers);
    println!("First part: {:?}", first_part);
    println!("Second part: {:?}", second_part);

    // Partial slicing
    let middle = &numbers[2..5];

    println!("Middle elements: {:?}", middle);

    // Complete array slice
    let complete_slice = &numbers[..];

    println!("Complete slice: {:?}", complete_slice);
}
