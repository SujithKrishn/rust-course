use m01_basics::exercises::*;

#[test]
fn converts_temperatures() {
    assert!((fahrenheit_to_celsius(32.0) - 0.0).abs() < 1e-9);
    assert!((fahrenheit_to_celsius(212.0) - 100.0).abs() < 1e-9);
    assert!((fahrenheit_to_celsius(-40.0) - -40.0).abs() < 1e-9);
}

#[test]
fn fizzbuzz_works() {
    assert_eq!(fizzbuzz(1), "1");
    assert_eq!(fizzbuzz(3), "Fizz");
    assert_eq!(fizzbuzz(5), "Buzz");
    assert_eq!(fizzbuzz(15), "FizzBuzz");
    assert_eq!(fizzbuzz(30), "FizzBuzz");
    assert_eq!(fizzbuzz(14), "14");
}

#[test]
fn fibonacci_works() {
    let expected = [0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55];
    for (n, want) in expected.iter().enumerate() {
        assert_eq!(fibonacci(n as u32), *want, "fibonacci({n})");
    }
    assert_eq!(fibonacci(90), 2_880_067_194_370_816_120);
}

#[test]
fn primes_work() {
    let primes = [2, 3, 5, 7, 11, 13, 97, 7919];
    let composites = [0, 1, 4, 6, 9, 15, 100, 7917];
    for p in primes {
        assert!(is_prime(p), "{p} should be prime");
    }
    for c in composites {
        assert!(!is_prime(c), "{c} should not be prime");
    }
}

#[test]
fn collatz_works() {
    assert_eq!(collatz_steps(0), None);
    assert_eq!(collatz_steps(1), Some(0));
    assert_eq!(collatz_steps(2), Some(1));
    assert_eq!(collatz_steps(6), Some(8));
    assert_eq!(collatz_steps(27), Some(111));
}

#[test]
fn digit_sum_works() {
    assert_eq!(sum_of_digits(0), 0);
    assert_eq!(sum_of_digits(7), 7);
    assert_eq!(sum_of_digits(1234), 10);
    assert_eq!(sum_of_digits(999_999), 54);
}
