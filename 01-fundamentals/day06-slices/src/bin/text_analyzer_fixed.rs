fn analyze_text(text: &str) -> (&str, usize) {
    let mut words = text.split_whitespace();

    let first_word = match words.next() {
        Some(word) => word,
        None => return ("NO WORDS FOUND", 0),
    };

    let word_count = words.count() + 1;

    (first_word, word_count)
}

fn main() {
    // String
    let text = String::from("Rust Programming");
    let (first_word, word_count) = analyze_text(&text);
    println!("First Word : {}", first_word);
    println!("Word Count : {}", word_count);
    println!("Original Sentence : {}", text);

    // Without creating another owned String
    let (first_word_again, word_count_again) = analyze_text("Badhon the boss");
    println!("First Word : {}", first_word_again);
    println!("Word Count : {}", word_count_again);

    // Empty String
    let empty_str = "";
    let (first_word_emp, word_count_emp) = analyze_text(empty_str);
    println!("First Word : {}", first_word_emp);
    println!("Word Count : {}", word_count_emp);

    // Edge Cases
    println!("One word test : {:?}", analyze_text("BP"));
    println!(
        "Multiple space test : {:?}",
        analyze_text("   King   Badhon     George Cantor   ")
    );
}
