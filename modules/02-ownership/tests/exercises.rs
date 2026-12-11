use m02_ownership::exercises::*;

#[test]
fn longest_word() {
    assert_eq!(longest_word_len(""), 0);
    assert_eq!(longest_word_len("   "), 0);
    assert_eq!(longest_word_len("a bb ccc dd"), 3);
    assert_eq!(longest_word_len("  rust   is  wonderful "), 9);
}

#[test]
fn first_word_slices_input() {
    assert_eq!(first_word("hello world"), "hello");
    assert_eq!(first_word("   padded text"), "padded");
    assert_eq!(first_word("single"), "single");
    assert_eq!(first_word(""), "");
    assert_eq!(first_word("   "), "");

    // The result must be a view into the original, not a copy.
    let text = String::from("borrowed words");
    let w = first_word(&text);
    assert_eq!(w.as_ptr(), text.as_ptr());
}

#[test]
fn exclaim_mutates_in_place() {
    let mut s = String::from("hi");
    append_exclaim(&mut s);
    append_exclaim(&mut s);
    assert_eq!(s, "hi!!");
}

#[test]
fn ownership_round_trip() {
    let (s, n) = take_and_return_len(String::from("héllo"));
    assert_eq!(s, "héllo");
    assert_eq!(n, 6); // 'é' is two bytes
}

#[test]
fn swap_ends_cases() {
    let mut v = [1, 2, 3, 4];
    swap_ends(&mut v);
    assert_eq!(v, [4, 2, 3, 1]);

    let mut two = [1, 2];
    swap_ends(&mut two);
    assert_eq!(two, [2, 1]);

    let mut one = [7];
    swap_ends(&mut one);
    assert_eq!(one, [7]);

    let mut empty: [i32; 0] = [];
    swap_ends(&mut empty);

    // Works on a sub-slice of a vector, too.
    let mut vec = vec![9, 1, 2, 3, 9];
    swap_ends(&mut vec[1..4]);
    assert_eq!(vec, [9, 3, 2, 1, 9]);
}

#[test]
fn window_sums() {
    assert_eq!(max_window_sum(&[1, 2, 3, 4, 5], 2), Some(9));
    assert_eq!(max_window_sum(&[1, 2, 3, 4, 5], 5), Some(15));
    assert_eq!(max_window_sum(&[-3, -1, -2], 1), Some(-1));
    assert_eq!(max_window_sum(&[1, 2, 3], 0), None);
    assert_eq!(max_window_sum(&[1, 2, 3], 4), None);
    assert_eq!(max_window_sum(&[], 1), None);
}
