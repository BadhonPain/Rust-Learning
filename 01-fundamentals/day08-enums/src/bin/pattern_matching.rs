#[derive(Debug)]

enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Square(f64),
}

fn calculate_area(shape: Shape) -> f64
{
    let area = match shape {
        Shape :: Circle(r) => 3.1416*r*r,
        Shape :: Rectangle(width, height) => width*height,
        Shape :: Square(side) => side*side,
    };
    area
}

fn main() {
    let circle = Shape::Circle(5.0);
    let rectangle = Shape::Rectangle(3.4, 2.8);
    let square = Shape::Square(4.0);

    println!("Area of Circle : {:?}",calculate_area(circle));
    println!("Area of Rectangle : {:?}",calculate_area(rectangle));
    println!("Area of Square : {:?}",calculate_area(square));
}
