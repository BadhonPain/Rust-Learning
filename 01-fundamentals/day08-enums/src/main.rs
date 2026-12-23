#[derive(Debug)]

enum Notification {
    EMAIL(String),
    SMS(String),
    PUSH(String),
}

fn print_notification(notification: &Notification) {
    println!("{:?}", notification);
}
fn main() {
    let email = Notification::EMAIL(String::from("This is an email notification"));
    let sms = Notification::SMS(String::from("This is an sms notification"));
    let push = Notification::PUSH(String::from("This is an push notification"));

    print_notification(&email);
    print_notification(&sms);
    print_notification(&push);
}
