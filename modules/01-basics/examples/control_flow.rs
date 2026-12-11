//! `if` as an expression, the three kinds of loops, ranges and labels.

fn describe(n: i32) -> &'static str {
    if n < 0 {
        "negative"
    } else if n == 0 {
        "zero"
    } else {
        "positive"
    }
}

fn main() {
    // `if` is an expression.
    for n in [-3, 0, 7] {
        println!("{n} is {}", describe(n));
    }

    // `loop` can return a value through `break`.
    let mut attempts = 0;
    let first_square_over_50 = loop {
        attempts += 1;
        if attempts * attempts > 50 {
            break attempts * attempts;
        }
    };
    println!("first square over 50: {first_square_over_50}");

    // `while`
    let mut countdown = 3;
    while countdown > 0 {
        println!("{countdown}...");
        countdown -= 1;
    }
    println!("liftoff!");

    // `for` over ranges: exclusive, inclusive, reversed, stepped.
    print!("0..5      :");
    for i in 0..5 {
        print!(" {i}");
    }
    print!("\n0..=5     :");
    for i in 0..=5 {
        print!(" {i}");
    }
    print!("\n(0..10).rev().step_by(3):");
    for i in (0..10).rev().step_by(3) {
        print!(" {i}");
    }
    println!();

    // `enumerate` gives (index, item).
    for (i, fruit) in ["apple", "banana", "cherry"].iter().enumerate() {
        println!("{i}: {fruit}");
    }

    // Labelled break exits an outer loop.
    'outer: for a in 1..10 {
        for b in 1..10 {
            if a * b == 42 {
                println!("found {a} * {b} = 42");
                break 'outer;
            }
        }
    }
}
