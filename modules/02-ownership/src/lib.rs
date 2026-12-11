//! # Module 02: Ownership and Borrowing
//!
//! Your exercises live in `src/exercises.rs`. Run the tests with
//! `cargo test -p m02_ownership` and make them pass.
//! Stuck? The reference answers are in `src/solutions.rs`
//! (`cargo test -p m02_ownership --features solutions`).

#[cfg(not(feature = "solutions"))]
pub mod exercises;

#[cfg(feature = "solutions")]
#[path = "solutions.rs"]
pub mod exercises;
