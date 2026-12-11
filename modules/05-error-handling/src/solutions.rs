//! Reference solutions for module 05. Try the exercises first!

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

pub fn parse_positive(s: &str) -> Result<u32, String> {
    let n: u32 = s.trim().parse().map_err(|_| "not a number".to_string())?;
    if n == 0 {
        return Err("must be positive".to_string());
    }
    Ok(n)
}

#[derive(Debug, PartialEq)]
pub enum PercentError {
    Empty,
    NotANumber,
    OutOfRange(i64),
}

impl fmt::Display for PercentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PercentError::Empty => write!(f, "empty input"),
            PercentError::NotANumber => write!(f, "not a number"),
            PercentError::OutOfRange(n) => write!(f, "{n} is out of range 0..=100"),
        }
    }
}

impl Error for PercentError {}

pub fn parse_percentage(s: &str) -> Result<u8, PercentError> {
    let s = s.trim();
    if s.is_empty() {
        return Err(PercentError::Empty);
    }
    let n: i64 = s.parse().map_err(|_| PercentError::NotANumber)?;
    u8::try_from(n)
        .ok()
        .filter(|&p| p <= 100)
        .ok_or(PercentError::OutOfRange(n))
}

pub fn sum_strs(items: &[&str]) -> Result<i64, ParseIntError> {
    items.iter().map(|s| s.trim().parse::<i64>()).sum()
}

pub fn first_even_square(v: &[i32]) -> Option<i32> {
    v.iter().find(|&&x| x % 2 == 0).map(|&x| x * x)
}

#[derive(Debug, PartialEq, Eq)]
pub enum DivError {
    DivideByZero,
    Overflow,
}

pub fn divide(a: i32, b: i32) -> Result<i32, DivError> {
    if b == 0 {
        return Err(DivError::DivideByZero);
    }
    a.checked_div(b).ok_or(DivError::Overflow)
}

#[derive(Debug)]
pub enum KvError {
    MissingEquals,
    EmptyKey,
    BadValue(ParseIntError),
}

impl fmt::Display for KvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KvError::MissingEquals => write!(f, "missing '='"),
            KvError::EmptyKey => write!(f, "empty key"),
            KvError::BadValue(e) => write!(f, "bad value: {e}"),
        }
    }
}

impl Error for KvError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            KvError::BadValue(e) => Some(e),
            _ => None,
        }
    }
}

impl From<ParseIntError> for KvError {
    fn from(e: ParseIntError) -> Self {
        KvError::BadValue(e)
    }
}

pub fn parse_kv(line: &str) -> Result<(String, i32), KvError> {
    let (key, value) = line.split_once('=').ok_or(KvError::MissingEquals)?;
    let key = key.trim();
    if key.is_empty() {
        return Err(KvError::EmptyKey);
    }
    let value: i32 = value.trim().parse()?;
    Ok((key.to_string(), value))
}

pub fn load_total(lines: &[&str]) -> Result<i32, Box<dyn Error>> {
    let mut total = 0;
    for line in lines {
        let (_, value) = parse_kv(line)?;
        total += value;
    }
    Ok(total)
}
