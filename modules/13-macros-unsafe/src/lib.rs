//! # Module 13: Macros and Unsafe Rust
//!
//! Your exercises live in `src/exercises.rs`. Run the tests with
//! `cargo test -p m13_macros_unsafe` and make them pass.
//! Stuck? The reference answers are in `src/solutions.rs`
//! (`cargo test -p m13_macros_unsafe --features solutions`).

#[cfg(not(feature = "solutions"))]
pub mod exercises;

#[cfg(feature = "solutions")]
#[path = "solutions.rs"]
pub mod exercises;
