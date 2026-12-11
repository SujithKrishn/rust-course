//! # Module 07: Lifetimes
//!
//! Your exercises live in `src/exercises.rs`. Run the tests with
//! `cargo test -p m07_lifetimes` and make them pass.
//! Stuck? The reference answers are in `src/solutions.rs`
//! (`cargo test -p m07_lifetimes --features solutions`).

#[cfg(not(feature = "solutions"))]
pub mod exercises;

#[cfg(feature = "solutions")]
#[path = "solutions.rs"]
pub mod exercises;
