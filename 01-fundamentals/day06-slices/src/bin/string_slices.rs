fn main() {
    let language = String::from("Rust Programming");

    // Slicing specific portions
    let first_word = &language[0..4];
    let second_word = &language[5..16];

    println!("Original: {language}");
    println!("First word: {first_word}");
    println!("Second word: {second_word}");

    // Different slice syntaxes
    let text = String::from("RustLang");

    println!("First four: {}", &text[..4]);
    println!("Last four: {}", &text[4..]);
    println!("Complete string: {}", &text[..]);

    // Multiple immutable slices
    let part1 = &text[0..4];
    let part2 = &text[4..];

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
