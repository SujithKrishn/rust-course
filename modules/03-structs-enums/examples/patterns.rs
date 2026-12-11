//! A tour of pattern syntax.

#[allow(clippy::manual_range_patterns)] // `1 | 2 | 3` is shown on purpose to teach or-patterns
fn bucket(n: i32) -> &'static str {
    match n {
        i32::MIN..=-1 => "negative",
        0 => "zero",
        1 | 2 | 3 => "small",
        4..=9 => "medium",
        x if x % 2 == 0 => "big even",
        _ => "big odd",
    }
}

fn point(p: (i32, i32)) -> String {
    match p {
        (0, 0) => "origin".to_string(),
        (x, 0) | (0, x) => format!("on an axis at {x}"),
        (x, y) if x == y => format!("on the diagonal at {x}"),
        (x, y) => format!("at ({x}, {y})"),
    }
}

fn slice_shape(v: &[i32]) -> String {
    match v {
        [] => "empty".to_string(),
        [one] => format!("just {one}"),
        [first, .., last] if first == last => format!("bookends {first}"),
        [first, rest @ ..] => format!("{first} then {} more", rest.len()),
    }
}

#[derive(Debug)]
struct Person {
    name: &'static str,
    age: u8,
}

fn category(p: &Person) -> String {
    match p {
        Person { age: 0..=12, name } => format!("{name} is a child"),
        Person { age: a @ 13..=19, name } => format!("{name} is a teen ({a})"),
        Person { name, .. } => format!("{name} is an adult"),
    }
}

fn parse_pair(s: &str) -> Option<(i32, i32)> {
    let (a, b) = s.split_once(',')?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

fn main() {
    for n in [-5, 0, 2, 7, 12, 13] {
        println!("{n:>3} -> {}", bucket(n));
    }
    for p in [(0, 0), (4, 0), (0, -2), (3, 3), (1, 2)] {
        println!("{p:?} -> {}", point(p));
    }
    for v in [&[][..], &[7], &[1, 2, 1], &[1, 2, 3, 4]] {
        println!("{v:?} -> {}", slice_shape(v));
    }
    for p in [
        Person { name: "Kit", age: 8 },
        Person { name: "Lee", age: 16 },
        Person { name: "Max", age: 40 },
    ] {
        println!("{}", category(&p));
    }

    // if let / let else / while let / matches!
    if let Some((a, b)) = parse_pair("3, 4") {
        println!("parsed {a} and {b}");
    }
    let Some((a, b)) = parse_pair("10,20") else {
        panic!("expected a pair");
    };
    println!("let-else got {a} + {b} = {}", a + b);

    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        print!("{top} ");
    }
    println!();

    println!("is vowel? {}", matches!('e', 'a' | 'e' | 'i' | 'o' | 'u'));
}
