//! Module 04 exercises. Replace every `todo!()` and make `cargo test -p m04_collections` pass.
#![allow(unused_variables, unused_imports)]

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// Count how often each word occurs.
///
/// * Words are separated by whitespace.
/// * Compare case-insensitively (store the lowercase form).
/// * Strip leading/trailing characters that are not alphanumeric (`"Hello,"` -> `"hello"`).
/// * Skip tokens that end up empty (e.g. `"--"`).
pub fn word_frequencies(text: &str) -> HashMap<String, usize> {
    todo!()
}

/// Return the distinct values of `v`, sorted ascending.
pub fn unique_sorted(v: Vec<i32>) -> Vec<i32> {
    todo!()
}

/// Are `a` and `b` anagrams? Ignore case, whitespace and punctuation
/// (only alphanumeric characters count).
pub fn is_anagram(a: &str, b: &str) -> bool {
    todo!()
}

/// Group words by their length (in `char`s). Within each group keep the input order.
pub fn group_by_length(words: &[&str]) -> BTreeMap<usize, Vec<String>> {
    todo!()
}

/// Reverse the order of whitespace-separated words, joining with a single space.
/// `"  the sky  is blue "` -> `"blue is sky the"`.
pub fn reverse_words(s: &str) -> String {
    todo!()
}

/// Find two *different* positions `i < j` with `nums[i] + nums[j] == target`.
/// Aim for O(n) using a `HashMap` from value to index. Return `None` if there is no such pair.
pub fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    todo!()
}

/// Capitalise the first letter of every word and lowercase the rest.
/// Words are separated by whitespace in the input and by a single space in the output.
/// `"hELLO wORLD"` -> `"Hello World"`.
pub fn title_case(s: &str) -> String {
    todo!()
}
