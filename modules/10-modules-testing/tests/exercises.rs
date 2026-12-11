//! Integration tests: a separate crate that can only use the *public* API.

use m10_modules_testing::exercises::bank::{Account, AccountError, Transaction};
use m10_modules_testing::exercises::is_leap_year;
use m10_modules_testing::exercises::stats::{mean, median, mode};
use m10_modules_testing::exercises::text::{slugify, truncate};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn slugs() {
    assert_eq!(slugify("Hello, World!"), "hello-world");
    assert_eq!(slugify("  Rust -- is   FUN  "), "rust-is-fun");
    assert_eq!(slugify("already-a-slug"), "already-a-slug");
    assert_eq!(slugify("Version 2.0 (beta)"), "version-2-0-beta");
    assert_eq!(slugify("***"), "");
    assert_eq!(slugify(""), "");
    assert_eq!(slugify("Ünï"), "n"); // non-ASCII letters are separators
}

#[test]
fn truncation() {
    assert_eq!(truncate("short", 10), "short");
    assert_eq!(truncate("exactly10!", 10), "exactly10!");
    assert_eq!(truncate("a very long sentence", 10), "a very ...");
    assert_eq!(truncate("héllo wörld", 8), "héllo...");
    assert_eq!(truncate("abcdef", 3), "...");
    assert_eq!(truncate("abcdef", 2), "..");
    assert_eq!(truncate("abcdef", 0), "");
    assert_eq!(truncate("", 5), "");
    assert!(truncate("日本語のテキストです", 6).chars().count() <= 6);
}

#[test]
fn mean_values() {
    assert!(close(mean(&[1.0, 2.0, 6.0]).unwrap(), 3.0));
    assert!(close(mean(&[-1.0, 1.0]).unwrap(), 0.0));
    assert_eq!(mean(&[]), None);
}

#[test]
fn median_values() {
    assert_eq!(median(&[]), None);
    assert!(close(median(&[7.0]).unwrap(), 7.0));
    assert!(close(median(&[3.0, 1.0, 2.0]).unwrap(), 2.0));
    assert!(close(median(&[4.0, 1.0, 3.0, 2.0]).unwrap(), 2.5));
    // The input must not be reordered.
    let data = [3.0, 1.0, 2.0];
    let _ = median(&data);
    assert_eq!(data, [3.0, 1.0, 2.0]);
}

#[test]
fn mode_values() {
    assert_eq!(mode(&[]), None);
    assert_eq!(mode(&[4]), Some(4));
    assert_eq!(mode(&[1, 2, 2, 3, 3, 3]), Some(3));
    assert_eq!(mode(&[5, 5, 1, 1, 9]), Some(1)); // tie -> smallest
    assert_eq!(mode(&[-2, -2, 7, 7]), Some(-2));
}

#[test]
fn account_happy_path() {
    let mut acct = Account::new("ada");
    assert_eq!(acct.owner(), "ada");
    assert_eq!(acct.balance(), 0);
    assert!(acct.history().is_empty());

    acct.deposit(100).unwrap();
    acct.withdraw(30).unwrap();
    acct.deposit(5).unwrap();
    assert_eq!(acct.balance(), 75);
    assert_eq!(
        acct.history(),
        &[
            Transaction::Deposit(100),
            Transaction::Withdrawal(30),
            Transaction::Deposit(5)
        ]
    );
}

#[test]
fn account_rejects_bad_operations_without_side_effects() {
    let mut acct = Account::new("bob");
    acct.deposit(50).unwrap();

    assert_eq!(acct.deposit(0), Err(AccountError::InvalidAmount));
    assert_eq!(acct.withdraw(0), Err(AccountError::InvalidAmount));
    assert_eq!(
        acct.withdraw(80),
        Err(AccountError::InsufficientFunds {
            needed: 80,
            available: 50
        })
    );
    assert_eq!(acct.balance(), 50);
    assert_eq!(acct.history().len(), 1, "failed operations must not be recorded");

    acct.withdraw(50).unwrap(); // exactly the balance is fine
    assert_eq!(acct.balance(), 0);
}

#[test]
fn account_error_messages() {
    assert_eq!(AccountError::InvalidAmount.to_string(), "amount must be positive");
    assert_eq!(
        AccountError::InsufficientFunds {
            needed: 10,
            available: 3
        }
        .to_string(),
        "insufficient funds: need 10, have 3"
    );
    let boxed: Box<dyn std::error::Error> = Box::new(AccountError::InvalidAmount);
    assert_eq!(boxed.to_string(), "amount must be positive");
}

#[test]
fn leap_years_from_the_outside() {
    assert!(is_leap_year(2024));
    assert!(!is_leap_year(1900));
}
