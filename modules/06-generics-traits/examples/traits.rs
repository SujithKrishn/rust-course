//! Defining and implementing traits, default methods, `impl Trait`,
//! operator overloading, associated types and blanket impls.

use std::fmt::{self, Display};
use std::ops::{Add, Mul};

trait Summary {
    fn author(&self) -> String;

    // Default implementation, may call required methods.
    fn summarize(&self) -> String {
        format!("(Read more from {}...)", self.author())
    }
}

struct Tweet {
    user: String,
    text: String,
}

struct Article {
    title: String,
    writer: String,
}

impl Summary for Tweet {
    fn author(&self) -> String {
        format!("@{}", self.user)
    }
}

impl Summary for Article {
    fn author(&self) -> String {
        self.writer.clone()
    }
    // Override the default.
    fn summarize(&self) -> String {
        format!("{}, by {}", self.title, self.writer)
    }
}

// `impl Trait` in argument position = generic with a bound.
fn notify(item: &impl Summary) -> String {
    format!("Breaking! {}", item.summarize())
}

// `impl Trait` in return position = "some type that implements this".
fn make_tweet() -> impl Summary {
    Tweet {
        user: "rustlang".into(),
        text: "Rust 2024 is here".into(),
    }
}

// ----- Operator overloading --------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq)]
struct Vec2 {
    x: f64,
    y: f64,
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Mul<f64> for Vec2 {
    type Output = Vec2;
    fn mul(self, k: f64) -> Vec2 {
        Vec2 {
            x: self.x * k,
            y: self.y * k,
        }
    }
}

impl Display for Vec2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({:.1}, {:.1})", self.x, self.y)
    }
}

// ----- Associated types ------------------------------------------------------
struct Evens {
    next: u32,
}

impl Iterator for Evens {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        let n = self.next;
        self.next += 2;
        Some(n)
    }
}

// ----- Blanket implementation ------------------------------------------------
trait Shout {
    fn shout(&self) -> String;
}

// Every type that is Display automatically gets `.shout()`.
impl<T: Display> Shout for T {
    fn shout(&self) -> String {
        self.to_string().to_uppercase() + "!"
    }
}

// ----- Standard conversion traits -------------------------------------------
struct Celsius(f64);
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

fn main() {
    let tweet = Tweet {
        user: "ferris".into(),
        text: "hello".into(),
    };
    let article = Article {
        title: "Traits".into(),
        writer: "Ada".into(),
    };
    println!("{}", tweet.summarize());
    println!("{}", article.summarize());
    println!("{}", notify(&tweet));
    println!("{}", make_tweet().summarize());
    let _ = &tweet.text;

    let v = Vec2 { x: 1.0, y: 2.0 } + Vec2 { x: 0.5, y: 0.5 } * 4.0;
    println!("{v}");

    let first: Vec<u32> = Evens { next: 0 }.take(5).collect();
    println!("{first:?}");
    // Because Evens implements Iterator we get map/filter/sum... for free.
    let total: u32 = Evens { next: 0 }.take_while(|&n| n < 10).sum();
    println!("{total}");

    println!("{} {} {}", "hello".shout(), 42.shout(), v.shout());

    let f: Fahrenheit = Celsius(100.0).into(); // Into comes free with From
    println!("{}°F", f.0);
}
