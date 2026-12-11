use m05_error_handling::exercises::*;
use std::error::Error;

#[test]
fn positive_numbers() {
    assert_eq!(parse_positive("42"), Ok(42));
    assert_eq!(parse_positive("  7  "), Ok(7));
    assert_eq!(parse_positive("0"), Err("must be positive".to_string()));
    assert_eq!(parse_positive("-3"), Err("not a number".to_string()));
    assert_eq!(parse_positive("abc"), Err("not a number".to_string()));
    assert_eq!(parse_positive(""), Err("not a number".to_string()));
}

#[test]
fn percentages() {
    assert_eq!(parse_percentage("0"), Ok(0));
    assert_eq!(parse_percentage(" 100 "), Ok(100));
    assert_eq!(parse_percentage("55"), Ok(55));
    assert_eq!(parse_percentage(""), Err(PercentError::Empty));
    assert_eq!(parse_percentage("   "), Err(PercentError::Empty));
    assert_eq!(parse_percentage("fifty"), Err(PercentError::NotANumber));
    assert_eq!(parse_percentage("101"), Err(PercentError::OutOfRange(101)));
    assert_eq!(parse_percentage("-5"), Err(PercentError::OutOfRange(-5)));
    assert_eq!(parse_percentage("100000"), Err(PercentError::OutOfRange(100_000)));
}

#[test]
fn percent_error_messages() {
    assert_eq!(PercentError::Empty.to_string(), "empty input");
    assert_eq!(PercentError::NotANumber.to_string(), "not a number");
    assert_eq!(PercentError::OutOfRange(150).to_string(), "150 is out of range 0..=100");
    // It must be usable as a trait object.
    let boxed: Box<dyn Error> = Box::new(PercentError::Empty);
    assert_eq!(boxed.to_string(), "empty input");
}

#[test]
fn summing_strings() {
    assert_eq!(sum_strs(&["1", " 2", "3 "]), Ok(6));
    assert_eq!(sum_strs(&[]), Ok(0));
    assert_eq!(sum_strs(&["-5", "5"]), Ok(0));
    assert!(sum_strs(&["1", "two", "3"]).is_err());
    assert!(sum_strs(&[""]).is_err());
}

#[test]
fn even_squares() {
    assert_eq!(first_even_square(&[1, 3, 4, 6]), Some(16));
    assert_eq!(first_even_square(&[2]), Some(4));
    assert_eq!(first_even_square(&[1, 3, 5]), None);
    assert_eq!(first_even_square(&[]), None);
}

#[test]
fn safe_division() {
    assert_eq!(divide(10, 2), Ok(5));
    assert_eq!(divide(-7, 2), Ok(-3));
    assert_eq!(divide(1, 0), Err(DivError::DivideByZero));
    assert_eq!(divide(0, 0), Err(DivError::DivideByZero));
    assert_eq!(divide(i32::MIN, -1), Err(DivError::Overflow));
    assert_eq!(divide(i32::MIN, 1), Ok(i32::MIN));
}

#[test]
fn key_value_parsing() {
    assert_eq!(parse_kv("a=1").unwrap(), ("a".to_string(), 1));
    assert_eq!(parse_kv("  width =  -20 ").unwrap(), ("width".to_string(), -20));
    assert!(matches!(parse_kv("novalue"), Err(KvError::MissingEquals)));
    assert!(matches!(parse_kv(" =5"), Err(KvError::EmptyKey)));
    assert!(matches!(parse_kv("k=abc"), Err(KvError::BadValue(_))));
    assert!(matches!(parse_kv("k="), Err(KvError::BadValue(_))));
}

#[test]
fn key_value_error_plumbing() {
    assert_eq!(KvError::MissingEquals.to_string(), "missing '='");
    assert_eq!(KvError::EmptyKey.to_string(), "empty key");

    let err = parse_kv("k=abc").unwrap_err();
    assert!(err.to_string().starts_with("bad value: "), "got {err}");
    assert!(err.source().is_some(), "BadValue must expose its source");
    assert!(KvError::EmptyKey.source().is_none());

    // The From impl lets `?` convert automatically.
    let converted: KvError = "x".parse::<i32>().unwrap_err().into();
    assert!(matches!(converted, KvError::BadValue(_)));
}

#[test]
fn loading_totals() {
    assert_eq!(load_total(&["a=1", "b=2", "c = 39"]).unwrap(), 42);
    assert_eq!(load_total(&[]).unwrap(), 0);
    let err = load_total(&["a=1", "oops", "c=3"]).unwrap_err();
    assert_eq!(err.to_string(), "missing '='");
    let err = load_total(&["a=zz"]).unwrap_err();
    assert!(err.to_string().starts_with("bad value"));
}
