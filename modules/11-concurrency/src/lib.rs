//! # Module 11: Concurrency
//!
//! Your exercises live in `src/exercises.rs`. Run the tests with
//! `cargo test -p m11_concurrency` and make them pass.
//! Stuck? The reference answers are in `src/solutions.rs`
//! (`cargo test -p m11_concurrency --features solutions`).

#[cfg(not(feature = "solutions"))]
pub mod exercises;

#[cfg(feature = "solutions")]
#[path = "solutions.rs"]
pub mod exercises;
