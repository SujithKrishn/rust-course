//! Reference solutions for module 08. Try the exercises first!

pub fn apply_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(f(x))
}

pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

pub fn make_counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}

pub fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    move |x| g(f(x))
}

pub fn sum_of_squares_of_evens(v: &[i32]) -> i32 {
    v.iter().filter(|&&x| x % 2 == 0).map(|&x| x * x).sum()
}

pub fn word_lengths(s: &str) -> Vec<usize> {
    s.split_whitespace().map(str::len).collect()
}

pub fn running_total(v: &[i32]) -> Vec<i32> {
    v.iter()
        .scan(0, |acc, &x| {
            *acc += x;
            Some(*acc)
        })
        .collect()
}

pub fn top_n(v: &[i32], n: usize) -> Vec<i32> {
    let mut sorted = v.to_vec();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    sorted.truncate(n);
    sorted
}

pub fn dot_product(a: &[i64], b: &[i64]) -> i64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

pub fn fib_iter() -> impl Iterator<Item = u64> {
    // Stops cleanly instead of overflowing: `checked_add` yields `None` past fib(93).
    std::iter::successors(Some((0u64, 1u64)), |&(a, b)| a.checked_add(b).map(|next| (b, next))).map(|(a, _)| a)
}
