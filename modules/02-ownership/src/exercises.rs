//! Module 02 exercises. Replace every `todo!()` and make `cargo test -p m02_ownership` pass.
#![allow(unused_variables)]

/// Length (in bytes) of the longest whitespace-separated word. Empty input -> 0.
///
/// Notice the parameter is `&str`: we only *borrow* the text.
pub fn longest_word_len(s: &str) -> usize {
    todo!()
}

/// Return the first whitespace-delimited word as a *slice of the input*
/// (no allocation). Leading whitespace is skipped. Empty/blank input -> `""`.
pub fn first_word(s: &str) -> &str {
    todo!()
}

/// Append a single `'!'` to the caller's string, in place.
pub fn append_exclaim(s: &mut String) {
    todo!()
}

/// Take ownership of `s` and hand it back together with its byte length,
/// so the caller can keep using the string.
pub fn take_and_return_len(s: String) -> (String, usize) {
    todo!()
}

/// Swap the first and last elements of the slice in place.
/// Slices with fewer than two elements are left untouched.
pub fn swap_ends(v: &mut [i32]) {
    todo!()
}

/// The maximum sum over all contiguous windows of length `k`.
/// Returns `None` if `k == 0` or `k > v.len()`.
/// Hint: `slice.windows(k)`.
pub fn max_window_sum(v: &[i32], k: usize) -> Option<i32> {
    todo!()
}
