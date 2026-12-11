//! String slices and array slices.

fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(i) => &s[..i],
        None => s,
    }
}

fn sum(values: &[i32]) -> i32 {
    values.iter().sum()
}

#[allow(clippy::redundant_slicing)] // `&s[..]` is shown on purpose to teach range syntax
fn main() {
    let text = String::from("hello wide world");
    println!("first word: {}", first_word(&text)); // &String coerces to &str
    println!("literal:    {}", first_word("rust rocks")); // a literal is already &str

    // Range syntax.
    let s = "abcdef";
    println!("{} {} {} {}", &s[..2], &s[2..4], &s[4..], &s[..]);

    // Slices of arrays and vectors.
    let nums = [1, 2, 3, 4, 5];
    println!("sum of all   = {}", sum(&nums));
    println!("sum of [1..4] = {}", sum(&nums[1..4]));
    let v = vec![10, 20, 30];
    println!("sum of vec    = {}", sum(&v)); // &Vec<i32> coerces to &[i32]

    // Splitting a slice.
    let (head, tail) = nums.split_at(2);
    println!("{head:?} | {tail:?}");
    if let Some((first, rest)) = nums.split_first() {
        println!("first={first} rest={rest:?}");
    }

    // Slices are views, so they know their length but own nothing.
    let view: &[i32] = &nums[1..3];
    println!("view {view:?} has len {}", view.len());

    // Strings are UTF-8: slice by *byte* offsets on char boundaries.
    let crab = "🦀 rust";
    println!("{}", &crab[..4]); // the crab emoji is 4 bytes
    println!("chars: {}, bytes: {}", crab.chars().count(), crab.len());
    // &crab[..2] would panic: byte index 2 is not a char boundary.
}
