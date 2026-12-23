#[derive(Debug)]

enum Notification {
    Email(String),
    Sms(String),
    Push(String),
}

fn print_notification(notification: &Notification) {
    match notification {
        Notification::Email(message) => {
            println!("Email notification: {}", message);
        }

        Notification::Sms(message) => {
            println!("SMS notification: {}", message);
        }

        Notification::Push(message) => {
            println!("Push notification: {}", message);
        }
    }
}

fn main() {
    let email = Notification::Email(String::from("This is an email notification"));
    let sms = Notification::Sms(String::from("This is an sms notification"));
    let push = Notification::Push(String::from("This is an push notification"));

    print_notification(&email);
    print_notification(&sms);
    print_notification(&push);

}
