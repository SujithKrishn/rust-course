//! # Module 05: Error Handling
//!
//! Your exercises live in `src/exercises.rs`. Run the tests with
//! `cargo test -p m05_error_handling` and make them pass.
//! Stuck? The reference answers are in `src/solutions.rs`
//! (`cargo test -p m05_error_handling --features solutions`).

#[cfg(not(feature = "solutions"))]
pub mod exercises;

#[cfg(feature = "solutions")]
#[path = "solutions.rs"]
pub mod exercises;
