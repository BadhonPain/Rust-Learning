#[derive(Debug)]

struct Rectangle(f64, f64);

impl Rectangle {
    fn calculate_area(&self) -> f64 {
        self.0 * self.1
    }
}

fn main() {
    let rectangle1 = Rectangle(5.6, 4.2);
    let rectangle2 = Rectangle(7.0, 9.2);
    let rectangle3 = Rectangle(12.0, 7.0);

    println!("Area of Rectangle 01 : {:.2}", rectangle1.calculate_area());
    println!("Area of Rectangle 02 : {:.2}", rectangle2.calculate_area());
    println!("Area of Rectangle 03 : {:.2}", rectangle3.calculate_area());
}
