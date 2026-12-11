//! Module 08 exercises. Replace every `todo!()` and make `cargo test -p m08_closures_iterators` pass.
#![allow(unused_variables, unused_imports)]

// ------------------------------------------------------------ Closures

/// Call `f` on `x`, then call `f` on the result: `f(f(x))`.
pub fn apply_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    todo!()
}

/// Return a closure that adds `n` to its argument.
pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    // Placeholder closure so the stub compiles (a bare `todo!()` can't infer the `impl Fn` type).
    move |x| todo!()
}

/// Return a closure that, each time it is called, returns the next number
/// in `1, 2, 3, ...`. The state lives inside the closure.
pub fn make_counter() -> impl FnMut() -> u32 {
    // Placeholder closure so the stub compiles.
    || todo!()
}

/// Return `|x| g(f(x))`.
pub fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    // Placeholder closure so the stub compiles.
    move |x| todo!()
}

// ----------------------------------------------------------- Iterators

/// Sum of the squares of the even numbers. One iterator chain, no loops.
pub fn sum_of_squares_of_evens(v: &[i32]) -> i32 {
    todo!()
}

/// The byte length of every whitespace-separated word.
pub fn word_lengths(s: &str) -> Vec<usize> {
    todo!()
}

/// Running totals: `[1, 2, 3, 4]` -> `[1, 3, 6, 10]`. Hint: `scan`.
pub fn running_total(v: &[i32]) -> Vec<i32> {
    todo!()
}

/// The `n` largest values in descending order (fewer if `v` is shorter). Duplicates are kept.
pub fn top_n(v: &[i32], n: usize) -> Vec<i32> {
    todo!()
}

/// `a[0]*b[0] + a[1]*b[1] + ...` over the shorter of the two slices. Hint: `zip`.
pub fn dot_product(a: &[i64], b: &[i64]) -> i64 {
    todo!()
}

/// An *infinite* lazy iterator of Fibonacci numbers: `0, 1, 1, 2, 3, 5, ...`.
/// Hint: `std::iter::successors` or `from_fn`, or define your own struct.
pub fn fib_iter() -> impl Iterator<Item = u64> {
    // Placeholder iterator so the stub compiles (a bare `todo!()` can't infer the `impl Iterator` type).
    std::iter::from_fn(|| todo!())
}
