//! Module 10 exercises. Replace every `todo!()` and make `cargo test -p m10_modules_testing` pass.
//!
//! This file doubles as a mini library, so notice the module structure
//! (`text`, `stats`, `bank`), the doc tests, and the unit tests at the bottom.
#![allow(unused_variables, unused_imports, dead_code)]

// =============================================================== text

pub mod text {
    /// Turn a title into a URL-friendly slug: lowercase ASCII letters and digits,
    /// with every run of other characters collapsed into a single `-`, and no
    /// leading or trailing `-`.
    ///
    /// # Examples
    ///
    /// ```
    /// use m10_modules_testing::exercises::text::slugify;
    ///
    /// assert_eq!(slugify("Hello, World!"), "hello-world");
    /// assert_eq!(slugify("  Rust -- is   FUN  "), "rust-is-fun");
    /// assert_eq!(slugify("***"), "");
    /// ```
    pub fn slugify(s: &str) -> String {
        todo!()
    }

    /// Shorten `s` to at most `max` characters, ending in `"..."` when it was cut.
    ///
    /// * If `s` already fits (in `char`s, not bytes) return it unchanged.
    /// * If `max <= 3`, return `max` dots.
    /// * Otherwise return the first `max - 3` characters followed by `"..."`.
    ///
    /// # Examples
    ///
    /// ```
    /// use m10_modules_testing::exercises::text::truncate;
    ///
    /// assert_eq!(truncate("short", 10), "short");
    /// assert_eq!(truncate("a very long sentence", 10), "a very ...");
    /// assert_eq!(truncate("héllo wörld", 8), "héllo...");
    /// ```
    pub fn truncate(s: &str, max: usize) -> String {
        todo!()
    }
}

// =============================================================== stats

pub mod stats {
    /// Arithmetic mean, or `None` for an empty slice.
    ///
    /// ```
    /// use m10_modules_testing::exercises::stats::mean;
    ///
    /// assert_eq!(mean(&[1.0, 2.0, 6.0]), Some(3.0));
    /// assert_eq!(mean(&[]), None);
    /// ```
    pub fn mean(values: &[f64]) -> Option<f64> {
        todo!()
    }

    /// Median (middle value; the mean of the two middle values for an even count).
    /// `None` for an empty slice. Don't mutate the input: use the private `sorted` helper.
    pub fn median(values: &[f64]) -> Option<f64> {
        todo!()
    }

    /// The most frequent value. On a tie, the *smallest* of the tied values. `None` if empty.
    pub fn mode(values: &[i32]) -> Option<i32> {
        todo!()
    }

    /// A private helper: only code inside `stats` can call it.
    fn sorted(values: &[f64]) -> Vec<f64> {
        todo!()
    }
}

// =============================================================== bank

pub mod bank {
    use std::fmt;

    #[derive(Debug, PartialEq, Eq)]
    pub enum AccountError {
        /// Deposits and withdrawals must be greater than zero.
        InvalidAmount,
        /// Not enough money.
        InsufficientFunds { needed: u64, available: u64 },
    }

    /// `InvalidAmount` -> `"amount must be positive"`;
    /// `InsufficientFunds` -> `"insufficient funds: need {needed}, have {available}"`.
    impl fmt::Display for AccountError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            todo!()
        }
    }

    impl std::error::Error for AccountError {}

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Transaction {
        Deposit(u64),
        Withdrawal(u64),
    }

    /// An account whose balance can only change through `deposit` and `withdraw`.
    /// The fields are private, so no outside code can bypass the rules.
    #[derive(Debug)]
    pub struct Account {
        owner: String,
        balance: u64,
        history: Vec<Transaction>,
    }

    impl Account {
        /// A new account with a zero balance and an empty history.
        pub fn new(owner: &str) -> Self {
            todo!()
        }

        pub fn owner(&self) -> &str {
            todo!()
        }

        pub fn balance(&self) -> u64 {
            todo!()
        }

        /// Every successful transaction, oldest first. Failed ones are not recorded.
        pub fn history(&self) -> &[Transaction] {
            todo!()
        }

        /// Add `amount`. `amount == 0` is `Err(InvalidAmount)`.
        pub fn deposit(&mut self, amount: u64) -> Result<(), AccountError> {
            todo!()
        }

        /// Remove `amount`. `amount == 0` is `Err(InvalidAmount)`;
        /// more than the balance is `Err(InsufficientFunds { needed, available })`.
        pub fn withdraw(&mut self, amount: u64) -> Result<(), AccountError> {
            todo!()
        }
    }
}

// ============================================================== leap years

/// Gregorian leap-year rule: divisible by 4, except centuries, unless divisible by 400.
///
/// ```
/// use m10_modules_testing::exercises::is_leap_year;
///
/// assert!(is_leap_year(2024));
/// assert!(!is_leap_year(1900));
/// ```
pub fn is_leap_year(year: i32) -> bool {
    todo!()
}

// These are *unit tests*: they live next to the code and can see private items
// through `use super::*`. They run with `cargo test --lib`.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_leap_years() {
        assert!(is_leap_year(2024));
        assert!(is_leap_year(2000));
        assert!(is_leap_year(1996));
    }

    #[test]
    fn century_years_are_usually_not_leap_years() {
        assert!(!is_leap_year(1900));
        assert!(!is_leap_year(2100));
    }

    #[test]
    fn ordinary_years() {
        assert!(!is_leap_year(2023));
        assert!(!is_leap_year(2025));
    }

    // TODO: add your own test here - e.g. negative years, or year 0.
}
