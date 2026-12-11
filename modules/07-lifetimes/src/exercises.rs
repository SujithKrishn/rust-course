//! Module 07 exercises. Replace every `todo!()` and make `cargo test -p m07_lifetimes` pass.
//!
//! The signatures already carry the lifetime annotations. Your job is to implement the bodies
//! and, more importantly, to understand *why* each annotation is what it is.
#![allow(unused_variables, dead_code)]

// ------------------------------------------------------------------ 1.

/// Return the longer of the two strings (by byte length). On a tie, return `a`.
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!()
}

// ------------------------------------------------------------------ 2.

/// Return the first of the longest lines in `text` (by byte length), or `""` if there are none.
/// Notice there are no explicit lifetimes: elision rule 2 handles it.
pub fn longest_line(text: &str) -> &str {
    todo!()
}

// ------------------------------------------------------------------ 3.

/// A view over some text. It owns nothing, so it cannot outlive the text it borrows.
pub struct Highlighter<'a> {
    text: &'a str,
}

impl<'a> Highlighter<'a> {
    pub fn new(text: &'a str) -> Self {
        todo!()
    }

    /// The text up to and including the first `.`, `!` or `?`.
    /// If there is no terminator, the whole text.
    ///
    /// The return type is `&'a str` (not tied to `&self`), so the sentence stays usable
    /// after the `Highlighter` is dropped. The tests check that.
    pub fn first_sentence(&self) -> &'a str {
        todo!()
    }

    /// The whitespace-separated words, as slices of the original text.
    pub fn words(&self) -> Vec<&'a str> {
        todo!()
    }
}

// ------------------------------------------------------------------ 4.

/// An iterator over the whitespace-separated words of a string. Do not use
/// `split_whitespace` — practise slicing manually (`trim_start`, `find`, `split_at`).
pub struct Words<'a> {
    rest: &'a str,
}

impl<'a> Words<'a> {
    pub fn new(text: &'a str) -> Self {
        todo!()
    }
}

impl<'a> Iterator for Words<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        todo!()
    }
}

// ------------------------------------------------------------------ 5.

/// A `name = value` pair that borrows from the line it was parsed from.
#[derive(Debug, PartialEq)]
pub struct Setting<'a> {
    pub name: &'a str,
    pub value: &'a str,
}

impl<'a> Setting<'a> {
    /// Parse `"name = value"`: split on the first `=`, trim both sides.
    /// Return `None` if there is no `=` or the name is empty.
    /// No allocation: the fields must be slices of `line`.
    pub fn parse(line: &'a str) -> Option<Setting<'a>> {
        todo!()
    }
}
