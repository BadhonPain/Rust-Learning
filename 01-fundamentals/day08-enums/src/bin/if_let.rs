#[derive(Debug)]

enum LoginStatus {
    LoggedIn(String),
    LoggedOut,
    Blocked,
}


fn main() {
    let status = LoginStatus::LoggedIn(String::from("Badhon"));

    if let LoginStatus :: LoggedIn(user) = &status {
        println!("{user} logged in successfully !");
    }
    else {
        println!("Please Log in first then try again.");
    }

    println!("{:?}", status);

}
