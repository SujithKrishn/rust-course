//! Generic functions, structs, bounds, `where` clauses and const generics.

use std::fmt::{Debug, Display};

fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut iter = items.iter().copied();
    let mut best = iter.next()?;
    for item in iter {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

#[derive(Debug, Clone, PartialEq)]
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
    fn swap(self) -> Point<T> {
        Point { x: self.y, y: self.x }
    }
}

// Only available when T is f64.
impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        self.x.hypot(self.y)
    }
}

// Conditional method: needs Display on T.
impl<T: Display> Point<T> {
    fn show(&self) -> String {
        format!("<{}, {}>", self.x, self.y)
    }
}

// Two type parameters.
#[derive(Debug)]
struct Pair<A, B> {
    first: A,
    second: B,
}

impl<A, B> Pair<A, B> {
    fn map_first<C>(self, f: impl FnOnce(A) -> C) -> Pair<C, B> {
        Pair {
            first: f(self.first),
            second: self.second,
        }
    }
}

// `where` clauses keep long bounds readable.
fn describe_all<T, U>(left: &[T], right: &[U]) -> String
where
    T: Display,
    U: Debug,
{
    let l: Vec<String> = left.iter().map(|x| x.to_string()).collect();
    format!("{} | {:?}", l.join(","), right)
}

// Const generics: the length is part of the type.
fn sum_array<const N: usize>(values: [i32; N]) -> i32 {
    values.iter().sum()
}

#[derive(Debug)]
struct Matrix<const R: usize, const C: usize> {
    cells: [[i32; C]; R],
}

impl<const R: usize, const C: usize> Matrix<R, C> {
    fn transpose(&self) -> Matrix<C, R> {
        let mut cells = [[0; R]; C];
        for r in 0..R {
            for c in 0..C {
                cells[c][r] = self.cells[r][c];
            }
        }
        Matrix { cells }
    }
}

fn main() {
    // The compiler monomorphises `largest` three times.
    println!("{:?}", largest(&[3, 9, 2]));
    println!("{:?}", largest(&[1.5, -2.0]));
    println!("{:?}", largest(&['x', 'b', 'z']));
    println!("{:?}", largest::<i32>(&[]));

    let p = Point::new(3.0, 4.0);
    println!("{} dist={}", p.show(), p.distance_from_origin());
    println!("{:?}", Point::new("a", "b").swap());

    let pair = Pair {
        first: 20,
        second: "years",
    }
    .map_first(|n| n + 1);
    println!("{pair:?}");

    println!("{}", describe_all(&[1, 2, 3], &["a", "b"]));

    println!("{} {}", sum_array([1, 2, 3]), sum_array([10; 5]));
    let m = Matrix {
        cells: [[1, 2, 3], [4, 5, 6]],
    };
    println!("{:?}\n{:?}", m, m.transpose());
}
