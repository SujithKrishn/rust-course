use m04_collections::exercises::*;

#[test]
fn counts_words() {
    let freq = word_frequencies("The cat and the hat. THE END -- and, finally: cat!");
    assert_eq!(freq["the"], 3);
    assert_eq!(freq["cat"], 2);
    assert_eq!(freq["and"], 2);
    assert_eq!(freq["hat"], 1);
    assert_eq!(freq["end"], 1);
    assert_eq!(freq["finally"], 1);
    assert!(!freq.contains_key("--"));
    assert!(!freq.contains_key(""));
    assert_eq!(freq.len(), 6);
    assert!(word_frequencies("").is_empty());
}

#[test]
fn unique_sorted_values() {
    assert_eq!(unique_sorted(vec![3, 1, 2, 3, 1]), vec![1, 2, 3]);
    assert_eq!(unique_sorted(vec![]), Vec::<i32>::new());
    assert_eq!(unique_sorted(vec![-1, -1, 0, 5, 5]), vec![-1, 0, 5]);
}

#[test]
fn anagrams() {
    assert!(is_anagram("listen", "silent"));
    assert!(is_anagram("Dormitory", "dirty room"));
    assert!(is_anagram("A gentleman", "Elegant man!"));
    assert!(!is_anagram("hello", "world"));
    assert!(!is_anagram("abc", "abcc"));
    assert!(is_anagram("", "  "));
}

#[test]
fn grouping_by_length() {
    let groups = group_by_length(&["hi", "yo", "cat", "a", "dog", "hello", "héllo"]);
    assert_eq!(groups[&1], vec!["a"]);
    assert_eq!(groups[&2], vec!["hi", "yo"]);
    assert_eq!(groups[&3], vec!["cat", "dog"]);
    assert_eq!(groups[&5], vec!["hello", "héllo"]); // lengths count chars, not bytes
    assert_eq!(groups.keys().copied().collect::<Vec<_>>(), vec![1, 2, 3, 5]);
}

#[test]
fn reverses_words() {
    assert_eq!(reverse_words("the sky is blue"), "blue is sky the");
    assert_eq!(reverse_words("  hello   world  "), "world hello");
    assert_eq!(reverse_words("single"), "single");
    assert_eq!(reverse_words(""), "");
}

#[test]
fn two_sum_finds_pairs() {
    assert_eq!(two_sum(&[2, 7, 11, 15], 9), Some((0, 1)));
    assert_eq!(two_sum(&[3, 2, 4], 6), Some((1, 2)));
    assert_eq!(two_sum(&[3, 3], 6), Some((0, 1)));
    assert_eq!(two_sum(&[1, 2, 3], 100), None);
    assert_eq!(two_sum(&[5], 10), None); // can't reuse the same element
    assert_eq!(two_sum(&[], 0), None);
}

#[test]
fn title_cases() {
    assert_eq!(title_case("hello world"), "Hello World");
    assert_eq!(title_case("hELLO   wORLD"), "Hello World");
    assert_eq!(title_case("rust"), "Rust");
    assert_eq!(title_case(""), "");
    assert_eq!(title_case("élan vital"), "Élan Vital");
}
