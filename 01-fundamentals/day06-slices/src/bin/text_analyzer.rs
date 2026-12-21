fn analyze_text(text: &str) -> (&str, usize) {
    let mut first_word: &str = "";
    let mut is_first = true;
    let mut counter = 0;

    if text.trim() == "" {
        return ("NO WORDS FOUND", counter);
    }

    let trimmed: &str = text.trim();

    let bytes = trimmed.as_bytes();
    for (index, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            if is_first {
                first_word = &trimmed[..index];
                is_first = false;
            }
            counter += 1;
        }
    }

    if counter == 0 {
        return (text, counter + 1);
    }

    (first_word, counter + 1)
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
        analyze_text("   King Badhon George Cantor   ")
    );

    // Only Problem left : multiple spaces inside the sentece eg. Badhon Pain     Badol
    // fix : .split_whitespace() (Check in text_analyzer_fixed.rs)
}
