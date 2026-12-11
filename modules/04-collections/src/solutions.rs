//! Reference solutions for module 04. Try the exercises first!

use std::collections::{BTreeMap, BTreeSet, HashMap};

pub fn word_frequencies(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for token in text.split_whitespace() {
        let word = token.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
        if !word.is_empty() {
            *counts.entry(word).or_insert(0) += 1;
        }
    }
    counts
}

pub fn unique_sorted(v: Vec<i32>) -> Vec<i32> {
    v.into_iter().collect::<BTreeSet<_>>().into_iter().collect()
}

pub fn is_anagram(a: &str, b: &str) -> bool {
    fn normalise(s: &str) -> Vec<char> {
        let mut chars: Vec<char> = s
            .chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect();
        chars.sort_unstable();
        chars
    }
    normalise(a) == normalise(b)
}

pub fn group_by_length(words: &[&str]) -> BTreeMap<usize, Vec<String>> {
    let mut groups: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for word in words {
        groups.entry(word.chars().count()).or_default().push(word.to_string());
    }
    groups
}

pub fn reverse_words(s: &str) -> String {
    s.split_whitespace().rev().collect::<Vec<_>>().join(" ")
}

pub fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    let mut seen: HashMap<i32, usize> = HashMap::new();
    for (j, &n) in nums.iter().enumerate() {
        if let Some(&i) = seen.get(&(target - n)) {
            return Some((i, j));
        }
        seen.insert(n, j);
    }
    None
}

pub fn title_case(s: &str) -> String {
    s.split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first
                    .to_uppercase()
                    .chain(chars.flat_map(char::to_lowercase))
                    .collect::<String>(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
