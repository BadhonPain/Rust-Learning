#[derive(Debug)]

enum TrafficLight {
    RED,
    YELLOW,
    GREEN,
}

fn decide_action(color: &TrafficLight) {
    match color {
        TrafficLight::RED => println!("Stop"),
        TrafficLight::YELLOW => println!("Get Ready"),
        TrafficLight::GREEN => println!("Go"),
    }
}
fn main() {
    
    let color_green = TrafficLight::GREEN;
    decide_action(&color_green);
    let color_yellow = TrafficLight::YELLOW;
    decide_action(&color_yellow);
    let color_red = TrafficLight::RED;
    decide_action(&color_red);

    println!(
        "All colors are still accessible : {:?}, {:?}, {:?}",
        color_green, color_yellow, color_red
    );
}
