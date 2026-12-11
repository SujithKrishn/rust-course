//! Lifetime annotations on functions, elision, and `'static`.

/// The output lifetime is the *shorter* of the two inputs.
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

/// Only `x` flows to the output, so only `x` needs the annotation.
fn first_of<'a>(x: &'a str, _ignored: &str) -> &'a str {
    x
}

/// Elision rule 2: one input lifetime -> assigned to the output.
fn trim_prefix(s: &str) -> &str {
    s.strip_prefix("> ").unwrap_or(s)
}

/// Two outputs with *different* lifetimes.
fn split_label<'k, 'v>(key: &'k str, value: &'v str) -> (&'k str, &'v str) {
    (key.trim(), value.trim())
}

/// A `'static` return: literals live in the binary for the whole program.
fn season(month: u8) -> &'static str {
    match month {
        12 | 1 | 2 => "winter",
        3..=5 => "spring",
        6..=8 => "summer",
        _ => "autumn",
    }
}

fn main() {
    // Both strings live long enough: fine.
    let a = String::from("long string is long");
    {
        let b = String::from("xyz");
        let result = longest(&a, &b);
        println!("longest = {result}"); // used while `b` is still alive
    }

    // The result borrows from `a` only, so it is fine to use after `b` dies.
    let result;
    {
        let b = String::from("ignored");
        result = first_of(&a, &b);
    }
    println!("first_of = {result}");

    println!("{}", trim_prefix("> quoted"));
    println!("{:?}", split_label("  key ", " value  "));
    println!("{}", season(7));

    // What the borrow checker rejects (uncomment to see E0597):
    //
    // let result;
    // {
    //     let b = String::from("xyz");
    //     result = longest(&a, &b);
    // }
    // println!("{result}");
}
