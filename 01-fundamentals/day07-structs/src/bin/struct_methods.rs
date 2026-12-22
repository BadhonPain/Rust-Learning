#[derive(Debug)]

struct BankAccount {
    owner: String,
    balance: f64,
}

impl BankAccount {
    fn deposit(&mut self, amount: f64) {
        if amount.is_finite() && amount > 0.0 {
            // handles NaN and infinity
            self.balance += amount;
        }
    }

    fn withdraw(&mut self, amount: f64) -> bool {
        if self.balance >= amount && amount > 0.0 {
            self.balance -= amount;
            return true;
        }
        false
    }

    fn get_balance(&self) -> f64 {
        self.balance
    }
}

fn main() {
    let mut account = BankAccount {
        owner: String::from("Badhon"),
        balance: 100.0,
    };

    assert_eq!(account.owner, "Badhon");
    assert_eq!(account.get_balance(), 100.0);

    account.deposit(50.0);
    assert_eq!(account.get_balance(), 150.0);

    account.deposit(-20.0);
    assert_eq!(account.get_balance(), 150.0);

    assert!(account.withdraw(40.0));
    assert_eq!(account.get_balance(), 110.0);

    assert!(!account.withdraw(500.0));
    assert_eq!(account.get_balance(), 110.0);

    assert!(!account.withdraw(-10.0));
    assert_eq!(account.get_balance(), 110.0);

    assert!(account.withdraw(110.0));
    assert_eq!(account.get_balance(), 0.0);

    println!("All tests passed!");
}
