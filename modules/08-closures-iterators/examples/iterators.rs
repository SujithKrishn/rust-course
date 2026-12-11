//! Adaptors, consumers and laziness.

use std::collections::{HashMap, HashSet};

fn main() {
    let nums = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // The classic pipeline.
    let result: i32 = nums.iter().filter(|&&n| n % 2 == 0).map(|&n| n * n).sum();
    println!("sum of even squares = {result}");

    // Laziness: nothing runs until a consumer pulls.
    let pipeline = nums.iter().inspect(|n| print!("[saw {n}] ")).map(|n| n * 10);
    println!("pipeline built, nothing printed yet");
    let first_two: Vec<i32> = pipeline.take(2).collect();
    println!("\nfirst_two = {first_two:?}");

    // Infinite iterators + take.
    let squares_mod: Vec<u64> = (1u64..).map(|x| x * x).filter(|x| x % 3 == 1).take(5).collect();
    println!("{squares_mod:?}");

    // zip / enumerate / chain / rev / step_by / skip / take_while.
    let names = ["ada", "grace", "linus"];
    let ages = [36, 45, 28];
    for (i, (n, a)) in names.iter().zip(ages.iter()).enumerate() {
        println!("{i}: {n} is {a}");
    }
    let chained: Vec<_> = (1..=3).chain(7..=9).rev().collect();
    println!("{chained:?}");
    println!("{:?}", (0..20).step_by(5).collect::<Vec<_>>());
    println!("{:?}", nums.iter().skip(2).take_while(|&&n| n < 7).collect::<Vec<_>>());

    // flat_map / flatten / filter_map.
    let sentences = ["the quick fox", "jumps over"];
    let words: Vec<&str> = sentences.iter().flat_map(|s| s.split(' ')).collect();
    println!("{words:?}");
    let parsed: Vec<i32> = ["1", "x", "3", ""].iter().filter_map(|s| s.parse().ok()).collect();
    println!("{parsed:?}");
    let nested = vec![vec![1, 2], vec![], vec![3]];
    println!("{:?}", nested.into_iter().flatten().collect::<Vec<_>>());

    // fold / scan / min_by_key / max_by / position / any / all.
    let factorial: u64 = (1..=10).product();
    let csv = nums.iter().fold(String::new(), |mut acc, n| {
        if !acc.is_empty() {
            acc.push(',');
        }
        acc += &n.to_string();
        acc
    });
    let running: Vec<i32> = nums
        .iter()
        .scan(0, |acc, &n| {
            *acc += n;
            Some(*acc)
        })
        .collect();
    println!("10! = {factorial}, running = {running:?}\ncsv via fold = {csv}");
    let longest = names.iter().max_by_key(|n| n.len());
    let youngest = names.iter().zip(ages).min_by_key(|&(_, a)| a);
    println!("{longest:?} {youngest:?}");
    println!(
        "{:?} {} {}",
        nums.iter().position(|&n| n == 7),
        nums.iter().any(|&n| n > 9),
        nums.iter().all(|&n| n > 0)
    );

    // partition / unzip.
    let (evens, odds): (Vec<i32>, Vec<i32>) = nums.iter().partition(|&&n| n % 2 == 0);
    let (small, squares): (Vec<i32>, Vec<i32>) = (1..=4).map(|n| (n, n * n)).unzip();
    println!("{evens:?} {odds:?} {small:?} {squares:?}");

    // collect into many container types.
    let as_set: HashSet<i32> = [1, 2, 2, 3].into_iter().collect();
    let as_map: HashMap<&str, usize> = names.iter().map(|n| (*n, n.len())).collect();
    let as_string: String = ['r', 'u', 's', 't'].iter().collect();
    let all_or_nothing: Result<Vec<i32>, _> = ["1", "2", "3"].iter().map(|s| s.parse::<i32>()).collect();
    let none_if_any_missing: Option<Vec<i32>> = [Some(1), None].into_iter().collect();
    println!(
        "{} {} {as_string} {all_or_nothing:?} {none_if_any_missing:?}",
        as_set.len(),
        as_map["grace"]
    );

    // peekable: look ahead without consuming (tokenizers!).
    let mut chars = "123+45".chars().peekable();
    let mut tokens: Vec<String> = Vec::new();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() {
            let mut num = String::new();
            while let Some(&d) = chars.peek() {
                if !d.is_ascii_digit() {
                    break;
                }
                num.push(d);
                chars.next();
            }
            tokens.push(num);
        } else {
            tokens.push(c.to_string());
            chars.next();
        }
    }
    println!("{tokens:?}");

    // Mutating through iter_mut.
    let mut data = vec![1, 2, 3];
    data.iter_mut().for_each(|x| *x *= 100);
    println!("{data:?}");
}
