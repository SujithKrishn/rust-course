//! `Result`/`Option` basics and the combinator toolbox.

use std::num::ParseIntError;

fn parse_age(s: &str) -> Result<u8, ParseIntError> {
    s.trim().parse::<u8>()
}

fn main() {
    // Matching.
    for input in ["30", " 7 ", "300", "abc", ""] {
        match parse_age(input) {
            Ok(age) => println!("{input:?} -> age {age}"),
            Err(e) => println!("{input:?} -> error: {e}"),
        }
    }

    // Combinators.
    let doubled = parse_age("21").map(|a| a * 2);
    let fallback = parse_age("x").unwrap_or(18);
    let lazy = parse_age("x").unwrap_or_else(|e| {
        println!("(computing fallback because: {e})");
        0
    });
    // and_then chains a second fallible step: parse "10", then add the parsed "5".
    let chained = parse_age("10").and_then(|a| parse_age("5").map(|b| a + b));
    println!("{doubled:?} {fallback} {lazy} {chained:?}");

    // map_err changes the error type.
    let stringly: Result<u8, String> = parse_age("zz").map_err(|e| format!("invalid age: {e}"));
    println!("{stringly:?}");

    // Option <-> Result.
    let maybe: Option<i32> = Some(3);
    let as_result: Result<i32, &str> = maybe.ok_or("nothing there");
    let back: Option<i32> = as_result.ok();
    println!("{as_result:?} {back:?}");

    // Collecting many results into one.
    let good: Result<Vec<u8>, _> = "1,2,3".split(',').map(parse_age).collect();
    let bad: Result<Vec<u8>, _> = "1,x,3".split(',').map(parse_age).collect();
    println!("{good:?}\n{bad:?}");

    // Keep the good ones, report the bad ones.
    let (oks, errs): (Vec<_>, Vec<_>) = "1,x,3,y".split(',').map(parse_age).partition(Result::is_ok);
    let oks: Vec<u8> = oks.into_iter().map(Result::unwrap).collect();
    println!("{} ok {:?}, {} errors", oks.len(), oks, errs.len());

    // expect documents an invariant; unwrap_or_default is handy for "empty is fine".
    let port: u16 = "8080".parse().expect("literal is a valid port");
    let count: usize = "nope".parse().unwrap_or_default();
    println!("{port} {count}");
}
