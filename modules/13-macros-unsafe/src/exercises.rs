//! Module 13 exercises. Replace every `todo!()` and make `cargo test -p m13_macros_unsafe` pass.
#![allow(unused_variables, unused_imports, unused_macros)]

// ===================================================================== Macros
//
// `#[macro_export]` puts a macro at the crate root, so tests use it as
// `m13_macros_unsafe::max_of!(..)` no matter which module defines it.

/// `max_of!(1, 5, 3)` evaluates to `5`.
///
/// * one or more comma-separated expressions, optional trailing comma
/// * works for any type that supports `>` (integers, floats, `&str`, ...)
/// * each argument is evaluated exactly once
///
/// Hint: recurse. `max_of!(a)` is `a`; `max_of!(a, rest...)` compares `a` with `max_of!(rest...)`.
/// Use `$crate::max_of!` for the recursive call.
#[macro_export]
macro_rules! max_of {
    // PLACEHOLDER so the stub type-checks: replace these rules with your own.
    ($first:expr $(, $rest:expr)* $(,)?) => {
        $crate::exercises::stub_like($first)
    };
}

/// `hashmap! { "a" => 1, "b" => 2 }` builds a `HashMap`.
///
/// * zero or more `key => value` pairs, optional trailing comma
/// * `hashmap! {}` must work too (give the type from context)
#[macro_export]
macro_rules! hashmap {
    // PLACEHOLDER so the stub type-checks: replace this rule with your own.
    ($($k:expr => $v:expr),* $(,)?) => {
        $crate::exercises::stub_map(vec![$(($k, $v)),*])
    };
}

/// `count!(a, b, c)` evaluates to `3usize` **without evaluating the arguments**.
///
/// Hint: a rule for `()` and a recursive rule for `$head, $($tail),*`; or substitute each
/// argument with `()` inside an array: `[$(count!(@replace $x)),*].len()`.
#[macro_export]
macro_rules! count {
    // PLACEHOLDER so the stub type-checks: replace this rule with your own.
    ($($x:expr),* $(,)?) => {
        $crate::exercises::stub_usize()
    };
}

// ---- Scaffolding for the stubs above ----------------------------------------------------------
// A bare `todo!()` has type `!`, which can't be compared with an integer in the tests.
// These tiny typed helpers keep the *stubs* compiling. Delete them once your macros don't need them.
#[doc(hidden)]
pub fn stub_like<T>(_first: T) -> T {
    todo!()
}

#[doc(hidden)]
pub fn stub_map<K, V>(_pairs: Vec<(K, V)>) -> std::collections::HashMap<K, V> {
    todo!()
}

#[doc(hidden)]
pub fn stub_usize() -> usize {
    todo!()
}

// ===================================================================== Unsafe

/// Split a mutable slice into `[0, mid)` and `[mid, len)`, like `<[T]>::split_at_mut`,
/// but implemented with `from_raw_parts_mut`. Panic (with `assert!`) if `mid > len`.
///
/// Write a `// SAFETY:` comment explaining why your `unsafe` block is sound.
pub fn my_split_at_mut(slice: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    todo!()
}

/// Sum the slice by walking a raw pointer (`as_ptr`, then `add(i)`), not by iterating.
pub fn sum_via_pointer(values: &[i32]) -> i32 {
    todo!()
}

/// Read the `idx`th `i32` behind `ptr`, with no bounds check.
///
/// # Safety
/// `ptr` must be non-null, aligned, and point to at least `idx + 1` initialised `i32`s.
pub unsafe fn read_at(ptr: *const i32, idx: usize) -> i32 {
    todo!()
}

/// A **safe** wrapper around [`read_at`]: `None` when `idx` is out of bounds.
pub fn safe_read(values: &[i32], idx: usize) -> Option<i32> {
    todo!()
}

/// Reverse the slice in place using `std::ptr::swap` on raw pointers.
pub fn reverse_in_place_raw(values: &mut [i32]) {
    todo!()
}
