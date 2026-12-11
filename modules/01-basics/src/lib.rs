//! # Module 01: Basics
//!
//! Your exercises live in `src/exercises.rs`. Run the tests with
//! `cargo test -p m01_basics` and make them pass.
//! Stuck? The reference answers are in `src/solutions.rs`
//! (`cargo test -p m01_basics --features solutions`).

#[cfg(not(feature = "solutions"))]
pub mod exercises;

#[cfg(feature = "solutions")]
#[path = "solutions.rs"]
pub mod exercises;
