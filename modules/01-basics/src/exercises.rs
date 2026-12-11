//! Module 01 exercises. Replace every `todo!()` and make `cargo test -p m01_basics` pass.
#![allow(unused_variables)]

/// Convert degrees Fahrenheit to degrees Celsius: `(f - 32) * 5 / 9`.
pub fn fahrenheit_to_celsius(f: f64) -> f64 {
    todo!()
}

/// Classic FizzBuzz for a single number:
/// * multiples of 15 -> `"FizzBuzz"`
/// * multiples of 3  -> `"Fizz"`
/// * multiples of 5  -> `"Buzz"`
/// * otherwise the number itself as a string
pub fn fizzbuzz(n: u32) -> String {
    todo!()
}

/// The `n`th Fibonacci number, where `fibonacci(0) == 0` and `fibonacci(1) == 1`.
/// Use a loop (not recursion).
pub fn fibonacci(n: u32) -> u64 {
    todo!()
}

/// Is `n` prime? (`0` and `1` are not.) Trial division up to the square root is fine.
pub fn is_prime(n: u64) -> bool {
    todo!()
}

/// How many steps does it take the Collatz sequence starting at `n` to reach 1?
/// Rule: even -> `n / 2`, odd -> `3n + 1`. `collatz_steps(1) == 0`.
/// Return `None` for `n == 0` (the sequence never ends).
pub fn collatz_steps(n: u64) -> Option<u32> {
    todo!()
}

/// Sum of the decimal digits of `n`, e.g. `sum_of_digits(1234) == 10`.
pub fn sum_of_digits(n: u64) -> u64 {
    todo!()
}
