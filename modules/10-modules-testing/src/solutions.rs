//! Reference solutions for module 10. Try the exercises first!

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
        let mut slug = String::with_capacity(s.len());
        for c in s.chars() {
            if c.is_ascii_alphanumeric() {
                slug.push(c.to_ascii_lowercase());
            } else if !slug.is_empty() && !slug.ends_with('-') {
                slug.push('-');
            }
        }
        if slug.ends_with('-') {
            slug.pop();
        }
        slug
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
        if s.chars().count() <= max {
            return s.to_string();
        }
        if max <= 3 {
            return ".".repeat(max);
        }
        let mut out: String = s.chars().take(max - 3).collect();
        out.push_str("...");
        out
    }
}

pub mod stats {
    use std::collections::BTreeMap;

    /// Arithmetic mean, or `None` for an empty slice.
    ///
    /// ```
    /// use m10_modules_testing::exercises::stats::mean;
    ///
    /// assert_eq!(mean(&[1.0, 2.0, 6.0]), Some(3.0));
    /// assert_eq!(mean(&[]), None);
    /// ```
    pub fn mean(values: &[f64]) -> Option<f64> {
        if values.is_empty() {
            None
        } else {
            Some(values.iter().sum::<f64>() / values.len() as f64)
        }
    }

    pub fn median(values: &[f64]) -> Option<f64> {
        if values.is_empty() {
            return None;
        }
        let v = sorted(values);
        let mid = v.len() / 2;
        Some(if v.len() % 2 == 1 {
            v[mid]
        } else {
            (v[mid - 1] + v[mid]) / 2.0
        })
    }

    pub fn mode(values: &[i32]) -> Option<i32> {
        let mut counts: BTreeMap<i32, usize> = BTreeMap::new();
        for &v in values {
            *counts.entry(v).or_insert(0) += 1;
        }
        // BTreeMap iterates in ascending key order; `max_by_key` returns the *last* maximum,
        // so iterate in reverse to make the smallest tied value win.
        counts
            .into_iter()
            .rev()
            .max_by_key(|&(_, count)| count)
            .map(|(value, _)| value)
    }

    fn sorted(values: &[f64]) -> Vec<f64> {
        let mut v = values.to_vec();
        v.sort_by(|a, b| a.total_cmp(b));
        v
    }
}

pub mod bank {
    use std::fmt;

    #[derive(Debug, PartialEq, Eq)]
    pub enum AccountError {
        InvalidAmount,
        InsufficientFunds { needed: u64, available: u64 },
    }

    impl fmt::Display for AccountError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                AccountError::InvalidAmount => write!(f, "amount must be positive"),
                AccountError::InsufficientFunds { needed, available } => {
                    write!(f, "insufficient funds: need {needed}, have {available}")
                }
            }
        }
    }

    impl std::error::Error for AccountError {}

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Transaction {
        Deposit(u64),
        Withdrawal(u64),
    }

    #[derive(Debug)]
    pub struct Account {
        owner: String,
        balance: u64,
        history: Vec<Transaction>,
    }

    impl Account {
        pub fn new(owner: &str) -> Self {
            Account {
                owner: owner.to_string(),
                balance: 0,
                history: Vec::new(),
            }
        }

        pub fn owner(&self) -> &str {
            &self.owner
        }

        pub fn balance(&self) -> u64 {
            self.balance
        }

        pub fn history(&self) -> &[Transaction] {
            &self.history
        }

        pub fn deposit(&mut self, amount: u64) -> Result<(), AccountError> {
            if amount == 0 {
                return Err(AccountError::InvalidAmount);
            }
            self.balance += amount;
            self.history.push(Transaction::Deposit(amount));
            Ok(())
        }

        pub fn withdraw(&mut self, amount: u64) -> Result<(), AccountError> {
            if amount == 0 {
                return Err(AccountError::InvalidAmount);
            }
            if amount > self.balance {
                return Err(AccountError::InsufficientFunds {
                    needed: amount,
                    available: self.balance,
                });
            }
            self.balance -= amount;
            self.history.push(Transaction::Withdrawal(amount));
            Ok(())
        }
    }
}

/// Gregorian leap-year rule: divisible by 4, except centuries, unless divisible by 400.
///
/// ```
/// use m10_modules_testing::exercises::is_leap_year;
///
/// assert!(is_leap_year(2024));
/// assert!(!is_leap_year(1900));
/// ```
pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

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

    #[test]
    fn year_zero_and_negative_years() {
        assert!(is_leap_year(0));
        assert!(is_leap_year(-4));
        assert!(!is_leap_year(-1));
    }
}
