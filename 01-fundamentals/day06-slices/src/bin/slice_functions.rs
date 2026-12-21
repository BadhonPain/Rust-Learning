fn calculate_sum(numbers: &[i32]) -> i32 {
    numbers.iter().sum()
}

fn find_max(numbers: &[i32]) -> i32 {
    *numbers
        .iter()
        .max()
        .expect("Cannot find maximum of an empty slice")
}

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

fn main() {
    // Test calculate_sum
    let numbers1 = [10, 20, 30, 40];

    println!("Sum: {}", calculate_sum(&numbers1));

    // Test find_max
    let numbers2 = [2, 4, 6, 8, 10, 12, 14];

    println!("Maximum: {}", find_max(&numbers2));

    // Test count_long_words
    let text = "Rust is a systems programming language";

    println!("Long words: {}", count_long_words(text, 5));

    // Original collections are still usable
    println!("Original array: {:?}", numbers2);
    println!("Original text: {text}");
}
