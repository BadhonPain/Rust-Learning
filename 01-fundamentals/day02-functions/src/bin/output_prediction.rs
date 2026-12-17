// Ex - 04

fn calculate(x: i32) -> i32 {
    let a = x + 5;

    let b = {
        let c = a * 2;
        c - 3
    };

    b + 10
}

fn main() {
    println!("{}", calculate(5));
}